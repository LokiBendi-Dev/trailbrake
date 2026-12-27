"""Tests of a crate, side by side."""

load("@rattle//bazel:rules.bzl", "CrateInfo", "rattle_test")

def _impl(ctx):
    files = [ctx.file._run, ctx.file._runner, ctx.executable.harness, ctx.executable.io_harness, ctx.attr.crate[CrateInfo].test_list]
    script = ctx.actions.declare_file(ctx.label.name + ".sh")
    ctx.actions.write(script, "#!/bin/sh\nexec %s\n" % " ".join([file.short_path for file in files]), is_executable = True)
    return [DefaultInfo(executable = script, runfiles = ctx.runfiles(files))]

_sharded_test = rule(
    implementation = _impl,
    attrs = {
        "crate": attr.label(providers = [CrateInfo]),
        "harness": attr.label(executable = True, cfg = "target"),
        "io_harness": attr.label(executable = True, cfg = "target"),
        "_run": attr.label(default = "//tools/shards:run.sh", allow_single_file = True),
        "_runner": attr.label(default = "@rattle//bazel:run_tests.sh", allow_single_file = True),
    },
    test = True,
)

def rattle_sharded_test(name, crate, shards, o3 = False, proved = True):
    """A rattle_test whose tests run in so many processes side by side, as far as Bazel has processors free.

    It is worth it for a crate whose tests take minutes. NAME_in_one_row is the same without shards, which `//...` leaves out.
    """
    row = name + "_in_one_row"
    rattle_test(name = row, crate = crate, tags = ["manual"], o3 = o3, proved = proved)
    _sharded_test(
        name = name,
        crate = crate + ".tests",
        harness = row + "_harness",
        io_harness = row + "_io_harness",
        shard_count = shards,
    )
