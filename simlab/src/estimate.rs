//! What the car should do, worked out from its data by hand calculations that share no code with the
//! simulation. They treat the car as a point with quasi-static wheel loads.

use math::clamp;
use sim::Car;
use tb_types::DT;
use tyre::MagicFormula;

pub const GRAVITY: f64 = 9.81;
pub const KMH: f64 = 1.0 / 3.6;
/// The test driver shifts up at this share of the speed where the fuel is cut.
pub const SHIFT_POINT: f64 = 0.97;

pub struct Estimate<'a> {
    car: &'a Car,
    pub mass: f64,
    pub wheelbase: f64,
    /// Of the whole car's centre of mass.
    pub mass_height: f64,
    /// Static loads of both wheels of an axle.
    pub front_load: f64,
    pub rear_load: f64,
    /// Of the wheels' centres over the ground at rest.
    pub front_height: f64,
    pub rear_height: f64,
    /// That the loaded tyres roll on at rest. The tread keeps most of its length, so it follows only a
    /// third of what they sink.
    pub front_radius: f64,
    pub rear_radius: f64,
    /// Slip ratio where the tyre pushes hardest.
    pub front_slip: f64,
    pub rear_slip: f64,
    /// Of the axle that the engine turns.
    pub driven_radius: f64,
    pub driven_slip: f64,
}

pub struct Launch {
    pub seconds: f64,
    pub shifts: u32,
}

impl<'a> Estimate<'a> {
    pub fn of(car: &'a Car) -> Estimate<'a> {
        let chassis = &car.chassis;
        let (front, rear) = (&chassis.front, &chassis.rear);
        let wheelbase = front.position - rear.position;
        let front_wheels = 2.0 * front.unsprung_mass;
        let rear_wheels = 2.0 * rear.unsprung_mass;
        let mass = chassis.sprung_mass + front_wheels + rear_wheels;
        let front_load = (chassis.sprung_mass * -rear.position / wheelbase + front_wheels) * GRAVITY;
        let rear_load = (chassis.sprung_mass * front.position / wheelbase + rear_wheels) * GRAVITY;
        let front_sink = 0.5 * front_load / front.tyre_stiffness;
        let rear_sink = 0.5 * rear_load / rear.tyre_stiffness;
        let (front_height, rear_height) = (front.tyre_radius - front_sink, rear.tyre_radius - rear_sink);
        let moment =
            chassis.sprung_mass * chassis.mass_height + front_wheels * front_height + rear_wheels * rear_height;
        let front_radius = front.tyre_radius - front_sink / 3.0;
        let rear_radius = rear.tyre_radius - rear_sink / 3.0;
        let (front_slip, rear_slip) = (peak_slip(&car.front_tyre), peak_slip(&car.rear_tyre));
        let is_front_driven = car.powertrain.is_front_driven;
        Estimate {
            car,
            mass,
            wheelbase,
            mass_height: moment / mass,
            front_load,
            rear_load,
            front_height,
            rear_height,
            front_radius,
            rear_radius,
            front_slip,
            rear_slip,
            driven_radius: if is_front_driven { front_radius } else { rear_radius },
            driven_slip: if is_front_driven { front_slip } else { rear_slip },
        }
    }

    pub fn weight(&self) -> f64 {
        self.mass * GRAVITY
    }

    /// Of the axle that the engine turns: its tyres, its load at a speed, and how much of the car's push goes onto it. The
    /// front loses load to the rear.
    fn driven(&self, speed: f64) -> (&MagicFormula, f64, f64) {
        let (chassis, lever) = (&self.car.chassis, self.mass_height / self.wheelbase);
        if self.car.powertrain.is_front_driven {
            (&self.car.front_tyre, self.front_load + chassis.downforce_front * speed * speed, -lever)
        } else {
            (&self.car.rear_tyre, self.rear_load + chassis.downforce_rear * speed * speed, lever)
        }
    }

    /// Engine speed over wheel speed. The gear is held to those that the car has.
    pub fn ratio(&self, gear: usize) -> f64 {
        let ratios = &self.car.powertrain.gear_ratios;
        if gear == 0 || ratios.is_empty() {
            return 0.0;
        }
        ratios[gear.min(ratios.len()) - 1] * self.car.powertrain.final_ratio
    }

    pub fn air_and_rolling(&self, speed: f64) -> f64 {
        let rolling = self.car.front_tyre.rolling_resistance * self.front_load
            + self.car.rear_tyre.rolling_resistance * self.rear_load;
        self.car.chassis.drag * speed * speed + rolling
    }

    /// With the wheels' spin, whose edges move as fast as the car.
    fn rolling_mass(&self) -> f64 {
        self.mass + 4.0 * self.car.powertrain.wheel_inertia / (self.rear_radius * self.rear_radius)
    }

    /// `air_and_rolling` with what the air presses onto the tyres.
    fn resistance(&self, speed: f64) -> f64 {
        let (chassis, pressure) = (&self.car.chassis, speed * speed);
        self.air_and_rolling(speed)
            + self.car.front_tyre.rolling_resistance * chassis.downforce_front * pressure
            + self.car.rear_tyre.rolling_resistance * chassis.downforce_rear * pressure
    }

    /// The gear that is fastest at full throttle, and the speed in m/s where it meets the air and the tyres.
    pub fn top_speed(&self) -> (usize, f64) {
        let parts = &self.car.powertrain;
        let mut best = (1, 0.0);
        for gear in 1..parts.gear_ratios.len() + 1 {
            let ratio = self.ratio(gear);
            let (mut low, mut high) = (0.0, parts.speed_limit / ratio * self.driven_radius);
            for _ in 0..50 {
                let speed = 0.5 * (low + high);
                let resistance = self.resistance(speed);
                let (tyre, load, _) = self.driven(speed);
                let slip = resistance / (tyre.stiffness_forward * load);
                let engine = speed * (1.0 + slip) / self.driven_radius * ratio;
                let push = parts.torque.at(engine) * ratio * parts.efficiency / self.driven_radius;
                if engine < parts.speed_limit && push > resistance { low = speed } else { high = speed }
            }
            if low > best.1 {
                best = (gear, low);
            }
        }
        best
    }

    /// Whether the engine can get to this speed on a circle that takes all of the grip. The tyres then point at least 0.04 rad
    /// away from where they go, and that share of their force to the side slows the car.
    pub fn holds_on_circle(&self, speed: f64, radius: f64) -> bool {
        let parts = &self.car.powertrain;
        let mut push = 0.0_f64;
        for gear in 1..parts.gear_ratios.len() + 1 {
            let engine = speed / self.driven_radius * self.ratio(gear);
            if engine < parts.speed_limit {
                push = push.max(parts.torque.at(engine) * self.ratio(gear) * parts.efficiency / self.driven_radius);
            }
        }
        push > self.resistance(speed) + 0.04 * self.mass * speed * speed / radius
    }

    /// From `speed` to rest with nothing but the air and the tyres.
    pub fn coasting_distance(&self, speed: f64) -> f64 {
        self.distance_to_rest(speed, 0.0)
    }

    /// From `speed` to rest with a part of the pedal that locks no wheel.
    pub fn easy_braking_distance(&self, speed: f64, pedal: f64) -> f64 {
        let parts = &self.car.powertrain;
        let bias = parts.brake_bias;
        let force = parts.brake_torque * (bias / self.front_radius + (1.0 - bias) / self.rear_radius);
        self.distance_to_rest(speed, pedal * force)
    }

    /// Against a constant force in N as well.
    fn distance_to_rest(&self, speed: f64, force: f64) -> f64 {
        let (mut left, mut distance) = (speed, 0.0);
        while left > 0.0 && distance < 10_000.0 {
            distance += left * DT;
            left -= (self.resistance(left) + force) / self.rolling_mass() * DT;
        }
        distance
    }

    /// The most that the driven tyres can push, once the load that this moves has settled.
    fn traction(&self, speed: f64) -> f64 {
        let (tyre, at_rest, lever) = self.driven(speed);
        let mut force = 0.0;
        for _ in 0..30 {
            force = most_forward(tyre, at_rest + force * lever);
        }
        force
    }

    /// From rest to `target` in m/s at full throttle, but for what the driver takes back to keep the
    /// driven tyres at their peak. At the start the engine first revs up to twice its idling speed, and the
    /// clutch slips until the gearbox has caught up with that. The factor is a guess at an automatic
    /// clutch. After a shift the engine is cut until the flywheel has lost its surplus speed, and
    /// meanwhile the clutch passes on what the engine would make.
    pub fn launch(&self, target: f64) -> Launch {
        let parts = &self.car.powertrain;
        let radius = self.driven_radius;
        let wheel = parts.wheel_inertia / (radius * radius);
        let start_speed = 2.0 * parts.idle_speed;
        let start_torque = parts.torque.at(start_speed);
        let revving_up = parts.engine_inertia * (start_speed - parts.idle_speed) / start_torque.max(1.0);
        let mut launch = Launch { seconds: revving_up, shifts: 0 };
        let (mut speed, mut gear, mut slip, mut engine) = (0.0, 1, 0.0, 0.0);
        while speed < target && launch.seconds < 60.0 {
            let ratio = self.ratio(gear);
            // The car's force for each N m at the clutch.
            let lever = ratio * parts.efficiency / radius;
            let gearbox = speed * (1.0 + slip) / radius * ratio;
            let has_surplus = engine > gearbox;
            let (torque, flywheel) = if has_surplus {
                (parts.torque.at(engine), 0.0)
            } else if gearbox < start_speed {
                (start_torque, 0.0)
            } else {
                (parts.torque.at(gearbox), parts.engine_inertia * lever * ratio / radius)
            };
            let resistance = self.air_and_rolling(speed);
            let grip = self.traction(speed);
            let by_engine = (torque * lever - resistance) / (self.mass + 4.0 * wheel + flywheel);
            let by_grip = (grip - resistance) / (self.mass + 2.0 * wheel);
            let acceleration = by_engine.min(by_grip);
            let force = (self.mass + 2.0 * wheel) * acceleration + resistance;
            // The tyre's curve is close to an ellipse up to its peak.
            let share = clamp(force / grip, 0.0, 1.0);
            slip = self.driven_slip * (1.0 - (1.0 - share * share).max(0.0).sqrt());
            if has_surplus {
                engine += -(parts.engine_braking.at(engine) + force / lever) / parts.engine_inertia * DT;
            }
            speed += acceleration * DT;
            launch.seconds += DT;

            if gearbox >= SHIFT_POINT * parts.speed_limit && gear < parts.gear_ratios.len() {
                engine = gearbox - parts.engine_braking.at(gearbox) / parts.engine_inertia * parts.shift_time;
                speed -= self.air_and_rolling(speed) / self.mass * parts.shift_time;
                launch.seconds += parts.shift_time;
                launch.shifts += 1;
                gear += 1;
            }
        }
        launch
    }

    /// The distance from `speed` to rest in neutral, with the pedal where the first axle is about to lock.
    pub fn braking_distance(&self, speed: f64) -> f64 {
        let (mut left, mut distance) = (speed, 0.0);
        while left > 0.0 && distance < 1000.0 {
            distance += left * DT;
            left -= self.deceleration(left).max(0.1) * DT;
        }
        distance
    }

    /// The shortest distance in which the car can slow down from one speed to another, both in m/s: all tyres at their peak,
    /// whatever the brake balance, with the load that this moves to the front, and the air that presses and drags. ABS can
    /// get close to it, and nothing beats it.
    pub fn best_stop(&self, from: f64, to: f64) -> f64 {
        let chassis = &self.car.chassis;
        let (mut left, mut distance) = (from, 0.0);
        while left > to && distance < 1000.0 {
            let pressure = left * left;
            let mut force = 0.0;
            for _ in 0..30 {
                let moved = force * self.mass_height / self.wheelbase;
                force = most_forward(&self.car.front_tyre, self.front_load + moved + chassis.downforce_front * pressure)
                    + most_forward(&self.car.rear_tyre, self.rear_load - moved + chassis.downforce_rear * pressure);
            }
            distance += left * DT;
            left -= ((force + chassis.drag * pressure) / self.mass).max(0.1) * DT;
        }
        distance
    }

    fn deceleration(&self, speed: f64) -> f64 {
        let (chassis, parts) = (&self.car.chassis, &self.car.powertrain);
        let (front_radius, rear_radius) = (self.front_radius, self.rear_radius);
        let pressure = speed * speed;
        let mut force = 0.0;
        for _ in 0..30 {
            // The wheels' own spin has to be braked too.
            let slowing = force / self.mass;
            let front_spin = 2.0 * parts.wheel_inertia * slowing / front_radius;
            let rear_spin = 2.0 * parts.wheel_inertia * slowing / rear_radius;
            let moved = force * self.mass_height / self.wheelbase;
            let front_load = self.front_load + moved + chassis.downforce_front * pressure;
            let rear_load = self.rear_load - moved + chassis.downforce_rear * pressure;
            let front = most_forward(&self.car.front_tyre, front_load);
            let rear = most_forward(&self.car.rear_tyre, rear_load);
            let torque = parts
                .brake_torque
                .min((front * front_radius + front_spin) / parts.brake_bias.max(0.01))
                .min((rear * rear_radius + rear_spin) / (1.0 - parts.brake_bias).max(0.01));
            let new = (torque * parts.brake_bias - front_spin) / front_radius
                + (torque * (1.0 - parts.brake_bias) - rear_spin) / rear_radius;
            force = 0.5 * (force + new);
        }
        (force + chassis.drag * pressure) / self.mass
    }
}

/// The peak force of an axle's two tyres that share `load`.
fn most_forward(tyre: &MagicFormula, load: f64) -> f64 {
    let load = load.max(0.0);
    let excess = 0.5 * load / tyre.nominal_load - 1.0;
    tyre.grip_forward * (1.0 - tyre.load_sensitivity * excess) * load
}

fn peak_slip(tyre: &MagicFormula) -> f64 {
    let steepness = stiffness_scale(tyre.stiffness_forward, tyre.shape_forward, tyre.grip_forward);
    slip_at(1.0, steepness, tyre.shape_forward, tyre.curvature_forward)
}

/// The Magic Formula's `B`, which gives its curve the slope `stiffness` at no slip.
pub fn stiffness_scale(stiffness: f64, shape: f64, friction: f64) -> f64 {
    stiffness / (shape * friction)
}

/// The slip where the Magic Formula `sin(C atan(B x - E (B x - atan(B x))))` first gets to `share`.
pub fn slip_at(share: f64, steepness: f64, shape: f64, curvature: f64) -> f64 {
    let sine = clamp(share, 0.0, 1.0);
    let wanted = elementary::atan2(sine, ((1.0 - sine) * (1.0 + sine)).sqrt()) / shape;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..50 {
        let slip = 0.5 * (low + high);
        let x = steepness * slip;
        if elementary::atan(x - curvature * (x - elementary::atan(x))) < wanted {
            low = slip;
        } else {
            high = slip;
        }
    }
    low
}
