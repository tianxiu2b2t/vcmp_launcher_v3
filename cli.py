import argparse
import os
import shutil
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser(description="A cli for processing tauri")
# mode dev / build
parser.add_argument("mode", choices=["dev", "build"], help="dev or build")
parser.add_argument("--release", action="store_true", help="build in release mode")
args = parser.parse_args()

WINDOWS = os.name == "nt"
# Windows 7 目标是 Tier-3，rustup 不分发 std，需要 nightly + rust-src 配合 -Z build-std=std。
TOOLCHAIN = "nightly-2026-10-05"
VCMP_TARGET = "i686-win7-windows-msvc"
LAUNCHER_TARGET = "x86_64-win7-windows-msvc"
DEV_VCMP_TARGET = "i686-pc-windows-msvc" if WINDOWS else "i686-pc-windows-gnu"


def run(cmd, **kwargs):
    print("+", " ".join(str(part) for part in cmd))
    subprocess.run(cmd, check=True, **kwargs)


def ensure_win7_toolchain():
    run(["rustup", "toolchain", "install", TOOLCHAIN, "--component", "rust-src"])


def build_vcmp_core(target: str, win7: bool):
    if win7:
        ensure_win7_toolchain()
        run(
            [
                "cargo",
                f"+{TOOLCHAIN}",
                "build",
                "--locked",
                "--release",
                "-p",
                "vcmp_core",
                "--target",
                target,
                "-Z",
                "build-std=std",
            ]
        )
    else:
        run(["cargo", "+stable", "target", "add", target])
        run(["cargo", "+stable", "build", "--release", "-p", "vcmp_core", "--target", target])

    cp_build(Path(target) / "release" / "vcmp_core.exe")


def build_vcmp_downloader(target: str | None, win7: bool):
    if win7:
        ensure_win7_toolchain()
        cmd = [
            "cargo",
            f"+{TOOLCHAIN}",
            "build",
            "--locked",
            "--release",
            "-p",
            "downloader",
            "--bin",
            "vcmp_downloader",
        ]
        if target:
            cmd += ["--target", target]
        cmd += ["-Z", "build-std=std"]
    else:
        cmd = [
            "cargo",
            "+stable",
            "build",
            "--release",
            "-p",
            "downloader",
            "--bin",
            "vcmp_downloader",
        ]
        if target:
            cmd += ["--target", target]
    run(cmd)
    release_dir = (Path(target) / "release") if target else Path("release")
    filename = "vcmp_downloader.exe" if (target or WINDOWS) else "vcmp_downloader"
    cp_build(release_dir / filename, "vcmp_downloader.exe")


def cp_build(src: Path, rename: str | None = None):
    src = Path("target") / src
    dst = Path("build") / (src.name if rename is None else rename)
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def dev_tauri():
    run(["pnpm", "tauri", "dev"])


def build_tauri_win7():
    ensure_win7_toolchain()
    run(["pnpm", "build"])
    env = os.environ.copy()
    env.update(
        {
            "TAURI_ENV_TARGET_TRIPLE": LAUNCHER_TARGET,
            "TAURI_ENV_PLATFORM": "windows",
            "TAURI_ENV_ARCH": "x86_64",
            "TAURI_ENV_FAMILY": "windows",
        }
    )
    # 与 `tauri build` 的 release 构建一致：内嵌前端（custom-protocol）。
    run(
        [
            "cargo",
            f"+{TOOLCHAIN}",
            "build",
            "--locked",
            "--release",
            "-p",
            "vcmp_launcher",
            "--bins",
            "--target",
            LAUNCHER_TARGET,
            "--features",
            "tauri/custom-protocol",
            "-Z",
            "build-std=std",
        ],
        env=env,
    )
    print(f"artifact: target/{LAUNCHER_TARGET}/release/vcmp_launcher.exe")


if __name__ == "__main__":
    if args.mode == "build":
        if not WINDOWS:
            raise SystemExit("cli.py build 需要在 Windows（或 GitHub Actions）上交叉链接 MSVC 目标")
        # `--release` 保留只为兼容旧用法；build 模式始终产出 Windows 7 兼容的 release 产物。
        build_vcmp_core(VCMP_TARGET, win7=True)
        build_vcmp_downloader(LAUNCHER_TARGET, win7=True)
        build_tauri_win7()
    else:
        build_vcmp_core(DEV_VCMP_TARGET, win7=False)
        build_vcmp_downloader(None, win7=False)
        dev_tauri()
