"use strict";
// The track as a model in space, as maker.html shows it with the heights and the camber. x goes to the east, y to the north and z up, in m.
//
// All angles and heights are as in the game, and so is the ground, which ground.py explains. From far away the road would be
// a thread, so that it is drawn wider there. It leans as much as before then.

const VERTEX = `#version 300 es
layout(location = 0) in vec3 middle;
// From there. This is what gets larger from far away.
layout(location = 1) in vec3 off;
// Of the road, how far to the left of the middle and along the lap, half its width, and how far it leans into the turn. Of a
// car and of the land, where the surface looks to, and how far the land is within what belongs to the road.
layout(location = 2) in vec4 lie;
layout(location = 3) in float kind;
uniform mat4 camera;
uniform vec3 eye;
uniform float larger, behind;
out vec3 place;
out vec4 on;
flat out float what;
void main() {
  place = middle + larger * off;
  on = lie;
  what = kind;
  // The land counts as further away than it is, in the same direction. So it never covers the road that lies on it.
  vec3 seen = kind == 3.0 ? place + behind * normalize(place - eye) : place;
  gl_Position = camera * vec4(seen, 1.0);
}`;

const FRAGMENT = `#version 300 es
precision highp float;
in vec3 place;
in vec4 on;
flat in float what;
uniform vec3 eye;
uniform float far, rung, tint, low;
uniform bool raised;
out vec4 colour;

// 1 on a line of that half width at 0, which stays as wide as a pixel from far away.
float line(float x, float half_width, float pixel) {
  pixel = max(pixel, 0.0001);
  float wide = max(half_width, 0.6 * pixel);
  return (1.0 - smoothstep(wide - 0.5 * pixel, wide + 0.5 * pixel, abs(x))) * min(1.0, 2.0 * half_width / pixel + 0.35);
}

float rungs(float x, float pitch, float half_width) {
  return line((fract(x / pitch + 0.5) - 0.5) * pitch, half_width, fwidth(x));
}

void main() {
  if (what > 2.5 && what < 3.5 && on.w > 0.5) discard;
  vec3 normal = normalize(cross(dFdx(place), dFdy(place)));
  if (normal.z < 0.0) normal = -normal;
  if (what > 2.5) normal = normalize(on.xyz);
  float light = 0.62 + 0.38 * max(0.0, dot(normal, normalize(vec3(-0.5, 0.35, 0.8))));
  vec3 paint;
  if (what < 0.5) {
    float lean = on.w;
    vec3 strong = lean < 0.0 ? vec3(0.93, 0.42, 0.05) : vec3(0.08, 0.36, 0.86);
    float much = raised ? clamp((place.z - low) / 40.0, 0.0, 1.0) : min(1.0, abs(lean) / (lean < 0.0 ? 5.0 : 15.0));
    paint = mix(vec3(0.40, 0.40, 0.39), raised ? vec3(0.08, 0.36, 0.86) : strong, much * tint);
    if (raised && what > 0.1) paint = what > 0.3 ? vec3(0.82, 0.15, 0.15) : vec3(0.95, 0.60, 0.10);
    paint = mix(paint, vec3(1.0), 0.45 * rungs(on.y, rung, 0.15));
    paint = mix(paint, vec3(1.0), line(abs(on.x) - on.z + 0.4, 0.22, fwidth(on.x)));
    if (on.y < 3.0) paint = vec3(mod(floor(on.x / 1.5) + floor(on.y / 1.5), 2.0));
  } else if (what > 3.5) {
    paint = what < 4.5 ? vec3(0.88, 0.16, 0.13) : what < 5.5 ? vec3(0.16, 0.19, 0.23) : vec3(0.08);
  } else {
    paint = vec3(0.64, 0.74, 0.49);
    paint = mix(paint, vec3(0.57, 0.67, 0.42), 0.5 * max(rungs(place.x, 100.0, 0.2), rungs(place.y, 100.0, 0.2)));
    // The land's heights, every 5 m.
    if (what > 2.5) paint = mix(paint, vec3(0.36, 0.44, 0.24), 1.7 * smoothstep(0.35, 0.6, tint) * rungs(place.z - 2.5, 5.0, 0.0));
  }
  float haze = what > 0.5 && what < 3.5 ? smoothstep(0.35, 1.0, distance(place, eye) / far) : 0.0;
  colour = vec4(mix(paint * light, vec3(0.80, 0.88, 0.95), haze), 1.0);
}`;

// As behind the car in the game.
const EYE = 50 * Math.PI / 180;

// A car's boxes: from and to along it, across it and up, in m, and how it is painted.
const CAR = [[-2.1, 2.1, -0.9, 0.9, 0.3, 0.8, 4], [-1.4, 0.7, -0.75, 0.75, 0.8, 1.25, 5], ...[-1.3, 1.3].flatMap(x => [-0.95, 0.7].map(y => [x - 0.33, x + 0.33, y, y + 0.25, 0, 0.62, 6]))];

// Between the second and the third of four values, on a smooth curve through them.
function between([a, b, c, d], t) {
  return b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a)));
}

const smooth = t => t * t * (3 - 2 * t);
const portion = (x, from, to) => Math.max(0, Math.min(1, (x - from) / (to - from)));

// The land around the track, as ground.py has it: its height at a place, and what is drawn of it. `fine` is the road in short
// steps, along which the land is left out.
function landOf(stations, spots, fine) {
  const xs = stations.map(at => at.x), ys = stations.map(at => at.y), low = [Math.min(...xs), Math.min(...ys)], high = [Math.max(...xs), Math.max(...ys)];
  const mean = stations.reduce((sum, at) => sum + at.z, 0) / stations.length, margin = 260;
  const cell = Math.max(16, (Math.max(high[0] - low[0], high[1] - low[1]) + 2 * margin) / 110), corner = low.map(it => it - margin - cell);
  const [wide, high_] = [0, 1].map(k => Math.ceil((high[k] - low[k] + 2 * margin) / cell) + 3), raw = [];
  const flat = Float64Array.from(spots.flat());
  for (let row = 0; row < high_; row++) for (let column = 0; column < wide; column++) {
    const x = corner[0] + column * cell, y = corner[1] + row * cell;
    let total = 0, weights = 0;
    for (let i = 0; i < flat.length; i += 4) {
      const near = 1 / ((x - flat[i]) ** 2 + (y - flat[i + 1]) ** 2 + 100), much = near * near * flat[i + 3];
      total += much * flat[i + 2];
      weights += much;
    }
    const outside = Math.hypot(Math.max(low[0] - x, x - high[0], 0), Math.max(low[1] - y, y - high[1], 0));
    raw.push(total / weights + (mean - total / weights) * smooth(portion(outside, 40, margin - 10)));
  }
  const at = (rows, column, row) => rows[Math.max(0, Math.min(high_ - 1, row)) * wide + Math.max(0, Math.min(wide - 1, column))];
  const heights = raw.map((_, i) => {
    let sum = 0;
    for (const [p, a] of [[-1, 1], [0, 4], [1, 1]]) for (const [q, b] of [[-1, 1], [0, 4], [1, 1]]) sum += a * b * at(raw, i % wide + p, Math.floor(i / wide) + q) / 36;
    return sum;
  });
  const height = (x, y) => {
    const [across, along] = [(x - corner[0]) / cell, (y - corner[1]) / cell], [i, j] = [Math.floor(across), Math.floor(along)], [p, q] = [across - i, along - j];
    return (1 - q) * ((1 - p) * at(heights, i, j) + p * at(heights, i + 1, j)) + q * ((1 - p) * at(heights, i, j + 1) + p * at(heights, i + 1, j + 1));
  };
  // How far some places are within what belongs to the road: `more` for each cell's side.
  const more = 4, step = cell / more, within = new Float32Array((more * wide + 1) * (more * high_ + 1)).fill(-9);
  for (const { x, y, half, side, runs } of fine) {
    const most = half + Math.max(runs[1], runs[-1]) + 9, [from, to] = [-1, 1].map(way => [x - corner[0], y - corner[1]].map(it => Math.round((it + way * most) / step)));
    for (let row = from[1]; row <= to[1]; row++) for (let column = from[0]; column <= to[0]; column++) {
      const dx = corner[0] + column * step - x, dy = corner[1] + row * step - y, i = row * (more * wide + 1) + column;
      within[i] = Math.max(within[i], half + runs[dx * side[0] + dy * side[1] > 0 ? 1 : -1] - Math.hypot(dx, dy));
    }
  }
  const rows = [], normals = heights.map((_, i) => {
    const [column, row] = [i % wide, Math.floor(i / wide)], slope = (p, q) => (at(heights, column - p, row - q) - at(heights, column + p, row + q)) / (2 * cell);
    return [slope(1, 0), slope(0, 1)];
  });
  const spot = (column, row) => {
    // The last ones go on to the horizon.
    const rim = (k, count) => k === 0 ? -30000 : k === more * (count - 1) ? 30000 : 0, [x, y] = [corner[0] + column * step, corner[1] + row * step];
    const [i, j] = [Math.min(wide - 2, Math.floor(column / more)), Math.min(high_ - 2, Math.floor(row / more))], [p, q] = [column / more - i, row / more - j];
    const [nx, ny] = [0, 1].map(k => (1 - q) * ((1 - p) * normals[j * wide + i][k] + p * normals[j * wide + i + 1][k]) + q * ((1 - p) * normals[(j + 1) * wide + i][k] + p * normals[(j + 1) * wide + i + 1][k]));
    return [x + rim(column, wide), y + rim(row, high_), height(x, y), 0, 0, 0, nx, ny, 1, within[row * (more * wide + 1) + column], 3];
  };
  const cells = (column, row, size) => {
    const [a, b, c, d] = [spot(column, row), spot(column + size, row), spot(column + size, row + size), spot(column, row + size)];
    if (Math.min(a[9], b[9], c[9], d[9]) < 0.5) rows.push(...a, ...b, ...c, ...a, ...c, ...d);
  };
  for (let row = 0; row + 1 < high_; row++) for (let column = 0; column + 1 < wide; column++) {
    // Only near the road in small ones.
    let isNear = false;
    for (let q = 0; q <= more; q++) for (let p = 0; p <= more; p++) isNear ||= within[(more * row + q) * (more * wide + 1) + more * column + p] > -8;
    if (!isNear) cells(more * column, more * row, more);
    else for (let q = 0; q < more; q++) for (let p = 0; p < more; p++) cells(more * column + p, more * row + q, 1);
  }
  return { height, rows };
}

class Model {
  constructor(canvas) {
    this.canvas = canvas;
    // Whether the road's colour says how high it is, and not how far it leans.
    this.isRaised = false;
    this.camera = { x: 0, y: 0, z: 0, yaw: Math.PI / 2, pitch: 0.6, far: 2000, tiltX: 0, tiltY: 0 };
    this.count = 0;
    const gl = this.gl = canvas.getContext("webgl2", { antialias: true });
    if (!gl) return;
    const program = gl.createProgram();
    for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
      const shader = gl.createShader(kind);
      gl.shaderSource(shader, text);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "the shaders don't fit together");
    gl.useProgram(program);
    this.at = Object.fromEntries(["camera", "larger", "behind", "eye", "far", "rung", "tint", "low", "raised"].map(name => [name, gl.getUniformLocation(program, name)]));
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    let from = 0;
    [3, 3, 4, 1].forEach((size, i) => {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, size, gl.FLOAT, false, 44, 4 * from);
      from += size;
    });
    gl.enable(gl.DEPTH_TEST);
  }

  // Takes what maker.py says about the shape, and the stations where a car stands.
  set(shape, cars) {
    if (this.shape !== shape) this.build(shape);
    else if (this.cars === String(cars)) return;
    this.cars = String(cars);
    const rows = Float32Array.from(cars.flatMap(i => this.car(this.stations[i]))), { gl } = this;
    gl.bufferData(gl.ARRAY_BUFFER, 4 * (this.rows.length + rows.length), gl.DYNAMIC_DRAW);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.rows);
    gl.bufferSubData(gl.ARRAY_BUFFER, 4 * this.rows.length, rows);
    this.count = (this.rows.length + rows.length) / 11;
  }

  build(shape) {
    this.shape = shape;
    const { road, edges, tilts, leans, spots, runs, length } = shape, count = road.length;
    this.low = Math.min(...road.map(at => at[2]));
    // The road is of kind 0, or a little more where the roadster takes off or where it is too steep.
    const marks = new Map([...(shape.flying ?? []).map(i => [i, 0.2]), ...shape.steep.map(i => [i, 0.4])]);
    this.stations = road.map(([x, y, z], i) => {
      const [lx, ly] = edges[0][i], half = Math.hypot(lx - x, ly - y);
      return { x, y, z, half, runs: { 1: Math.max(1, runs[0][i]), [-1]: Math.max(1, runs[1][i]) }, side: [(lx - x) / half, (ly - y) / half], rise: Math.tan(tilts[i] * Math.PI / 180), lean: leans[i], s: i * length / count };
    });
    const more = 3, fine = this.stations.flatMap((_, i) => Array.from({ length: more }, (_, j) => {
      const four = [-1, 0, 1, 2].map(k => this.stations[(i + k + count) % count]), at = {}, t = j / more;
      for (const key of ["x", "y", "z", "half", "rise", "lean"]) at[key] = between(four.map(it => it[key]), t);
      const side = [0, 1].map(k => between(four.map(it => it.side[k]), t)), long = Math.hypot(...side);
      const runs = Object.fromEntries([1, -1].map(way => [way, four[1].runs[way] + t * (four[2].runs[way] - four[1].runs[way])]));
      return { ...at, runs, side: side.map(it => it / long), s: (i + t) * length / count };
    }));
    const land = this.land = landOf(this.stations, spots, fine);
    // From the left to the right: the verge, the road and the verge.
    const across = fine.map(at => {
      const verge = way => [1, 0.7, 0.4, 0.15, 0].map(part => {
        const beside = part * at.runs[way], u = way * (at.half + beside), scaled = way * (at.half + Math.min(3, beside));
        const [x, y] = [at.x + (u - scaled) * at.side[0], at.y + (u - scaled) * at.side[1]], road = u * at.rise, away = smooth(part);
        const height = away ? road + (land.height(at.x + u * at.side[0], at.y + u * at.side[1]) - at.z - road) * away : road;
        return [x, y, at.z + height - scaled * at.rise, scaled * at.side[0], scaled * at.side[1], scaled * at.rise];
      });
      return [...verge(1), ...verge(-1).reverse()];
    });
    const rows = land.rows, kinds = [1, 1, 1, 1, 0, 1, 1, 1, 1];
    for (let i = 0; i < fine.length; i++) {
      const k = (i + 1) % fine.length, [a, b] = [fine[i], fine[k]], next = a.s + length / fine.length;
      kinds.forEach((kind, j) => {
        const corner = (at, spots, s, n) => [...spots[j + n], n ? -at.half : at.half, s, at.half, at.lean, kind || (marks.get(Math.floor(i / more)) ?? 0)];
        const [p, q, r, t] = [corner(a, across[i], a.s, 0), corner(b, across[k], next, 0), corner(b, across[k], next, 1), corner(a, across[i], a.s, 1)];
        rows.push(...p, ...q, ...r, ...p, ...r, ...t);
      });
    }
    this.rows = Float32Array.from(rows);
  }

  // A car in the middle of the road, which leans with it.
  car(at) {
    const long = Math.hypot(1, at.rise), left = [at.side[0] / long, at.side[1] / long, at.rise / long], up = [-at.side[0] * at.rise / long, -at.side[1] * at.rise / long, 1 / long];
    const ahead = [at.side[1], -at.side[0], 0], rows = [];
    for (const [x0, x1, y0, y1, z0, z1, kind] of CAR) {
      const spot = (x, y, z, out) => [at.x, at.y, at.z, x * ahead[0] + y * left[0] + z * up[0], x * ahead[1] + y * left[1] + z * up[1], y * left[2] + z * up[2], ...out, 0, kind];
      const [xs, ys, zs] = [[x0, x1], [y0, y1], [z0, z1]], c = (i, j, k, out) => spot(xs[i], ys[j], zs[k], out);
      for (const n of [0, 1]) for (const face of [(p, q) => c(n, p, q, ahead.map(it => (2 * n - 1) * it)), (p, q) => c(p, n, q, left.map(it => (2 * n - 1) * it)), (p, q) => c(p, q, n, up.map(it => (2 * n - 1) * it))])
        rows.push(...face(0, 0), ...face(1, 0), ...face(1, 1), ...face(0, 0), ...face(1, 1), ...face(0, 1));
    }
    return rows;
  }

  // How much wider the road is drawn from as far away as that.
  larger(far = this.camera.far) {
    return Math.max(1, Math.min(4, far / 280));
  }

  // Where the camera is, and its directions to the right, up and ahead.
  look() {
    const { x, y, z, yaw, pitch, far, tiltX, tiltY } = this.camera, ahead = [Math.cos(yaw) * Math.cos(pitch), Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch)];
    const cross = ([a, b, c], [d, e, f]) => [b * f - c * e, c * d - a * f, a * e - b * d], level = 1 - portion(far, 30, 90);
    let right = cross(ahead, [tiltX * level, tiltY * level, 1]);
    right = right.map(it => it / Math.hypot(...right));
    const up = cross(right, ahead), eye = [x - far * ahead[0], y - far * ahead[1], z - far * ahead[2]];
    return { eye, right, up, ahead, zoom: this.canvas.clientHeight / 2 / Math.tan(EYE / 2) };
  }

  // Where the road is in the picture, `u` m to the left of its middle, in its pixels, or null behind the camera. It can be
  // taken as high as the road is `v` m to the left.
  project(at, u = 0, v = u) {
    const { eye, right, up, ahead, zoom } = this.look(), k = this.larger();
    const d = [at.x + k * u * at.side[0] - eye[0], at.y + k * u * at.side[1] - eye[1], at.z + k * v * at.rise - eye[2]];
    const [a, b, c] = [right, up, ahead].map(it => it[0] * d[0] + it[1] * d[1] + it[2] * d[2]);
    return c < 1 ? null : [this.canvas.clientWidth / 2 + zoom * a / c, this.canvas.clientHeight / 2 - zoom * b / c];
  }

  // The place under a pixel, as high as what the camera looks at, or null above the horizon.
  under(px, py) {
    const { eye, right, up, ahead, zoom } = this.look(), a = (px - this.canvas.clientWidth / 2) / zoom, b = (this.canvas.clientHeight / 2 - py) / zoom;
    const d = [0, 1, 2].map(i => ahead[i] + a * right[i] + b * up[i]), far = (this.camera.z - eye[2]) / d[2];
    return far > 0 && far < 20 * this.camera.far ? [eye[0] + far * d[0], eye[1] + far * d[1]] : null;
  }

  // A camera from which one sees all of the track, with the numbers above it.
  whole(yaw = Math.PI / 2, pitch = 0.5) {
    const xs = this.stations.map(at => at.x), ys = this.stations.map(at => at.y), old = this.camera;
    const some = this.stations.filter((_, i) => i % 8 === 0), { clientWidth: wide, clientHeight: high } = this.canvas;
    this.camera = { x: (Math.min(...xs) + Math.max(...xs)) / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2, z: this.stations.reduce((sum, at) => sum + at.z, 0) / this.stations.length, yaw, pitch, far: 200, tiltX: 0, tiltY: 0 };
    const fits = () => some.every(at => { const p = this.project(at); return p && p[0] > 60 && p[0] < wide - 60 && p[1] > 110 && p[1] < high - 90; });
    while (!fits() && this.camera.far < 8000) this.camera.far *= 1.04;
    const found = this.camera;
    this.camera = old;
    return found;
  }

  // The game's camera behind the car, a little further back so that all of the road's width is to be seen: above the road's
  // middle, and leaning by half as much as the road.
  beside(i) {
    const count = this.stations.length, pitch = this.shape.length / count, at = this.stations[i], from = this.stations[(i - Math.round(2.7 * at.half / pitch) + count) % count];
    const [dx, dy, dz] = [at.x - from.x, at.y - from.y, at.z + 0.3 - from.z - 2.1];
    return { x: at.x, y: at.y, z: at.z + 0.3, yaw: Math.atan2(dy, dx), pitch: -Math.atan2(dz, Math.hypot(dx, dy)), far: Math.hypot(dx, dy, dz), tiltX: -0.5 * at.rise * at.side[0], tiltY: -0.5 * at.rise * at.side[1] };
  }

  // Whether the land hides something from the camera. It counts from a little above the ground on.
  isHidden(at) {
    const { eye } = this.look(), up = at.z + 3;
    for (let part = 0.02; part < 0.96; part += 0.04) {
      const [x, y, z] = [at.x + part * (eye[0] - at.x), at.y + part * (eye[1] - at.y), up + part * (eye[2] - up)];
      if (this.land.height(x, y) > z) return true;
    }
    return false;
  }

  // From the side, a little above the road, so that one sees how it climbs: from where the land hides least of it.
  across(i) {
    const at = this.stations[i], far = 90, views = [1, -1].map(way => {
      const [dx, dy] = at.side.map(it => way * it), hides = pitch => {
        for (let part = 0.2; part < 1.01; part += 0.1) {
          const long = part * far * Math.cos(pitch);
          if (this.land.height(at.x - long * dx, at.y - long * dy) + 2 > at.z + 2 + part * far * Math.sin(pitch)) return true;
        }
        return false;
      };
      let pitch = 0.12;
      while (pitch < 1.2 && hides(pitch)) pitch += 0.02;
      return { x: at.x, y: at.y, z: at.z + 2, yaw: Math.atan2(dy, dx), pitch, far, tiltX: 0, tiltY: 0 };
    });
    const turned = view => 1 - Math.cos(view.yaw - this.camera.yaw);
    return views.sort((a, b) => a.pitch - b.pitch || turned(a) - turned(b))[0];
  }

  draw() {
    const { gl, canvas } = this, dots = window.devicePixelRatio || 1, [wide, high] = [canvas.clientWidth, canvas.clientHeight].map(it => Math.round(it * dots));
    if (canvas.width !== wide || canvas.height !== high) [canvas.width, canvas.height] = [wide, high];
    const { eye, right, up, ahead } = this.look(), { far } = this.camera, near = 0.02 * far, end = 6 * far + 8000, f = 1 / Math.tan(EYE / 2);
    const by = it => it[0] * eye[0] + it[1] * eye[1] + it[2] * eye[2], [sx, sy] = [f * high / wide, f], a = (end + near) / (end - near), b = 2 * end * near / (end - near);
    const matrix = [0, 1, 2].flatMap(i => [sx * right[i], sy * up[i], a * ahead[i], ahead[i]]).concat([-sx * by(right), -sy * by(up), -a * by(ahead) - b, -by(ahead)]);
    gl.viewport(0, 0, wide, high);
    gl.clearColor(0.80, 0.88, 0.95, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.uniformMatrix4fv(this.at.camera, false, matrix);
    gl.uniform1f(this.at.larger, this.larger());
    gl.uniform1f(this.at.behind, 0.3 + 0.05 * Math.max(0, far - 60));
    gl.uniform1f(this.at.tint, 0.35 + 0.5 * portion(far, 60, 400));
    gl.uniform3fv(this.at.eye, eye);
    gl.uniform1f(this.at.low, this.low);
    gl.uniform1i(this.at.raised, this.isRaised);
    gl.uniform1f(this.at.far, end);
    const pitch = far < 250 ? 10 : far < 750 ? 20 : 40;
    gl.uniform1f(this.at.rung, this.shape.length / Math.round(this.shape.length / pitch));
    gl.drawArrays(gl.TRIANGLES, 0, this.count);
  }
}
