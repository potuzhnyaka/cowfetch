# 🐮 cowfetch

> Minimal system fetch in Gentoo colors, with a cow.

cowfetch shows your system info next to the classic ASCII cow, styled in a
pink / magenta / purple palette inspired by Gentoo. It's written in Rust,
depends only on `sysinfo`, compiles in a couple of seconds, and runs in a few
milliseconds — no config files, no daemons, no startup hooks.

**What it shows:** OS · Kernel · Uptime · Shell · Terminal · DE/WM · Local IP ·
CPU · Load average · CPU % · Memory · Swap · Disk `/` · Battery · Package count.

**Why cowfetch?**
- 🐮 The cow, obviously.
- 🌸 Gentoo-flavored palette (256-color ANSI, no extra crates).
- ⚡ One binary, one dependency (`sysinfo`).
- 🧩 Graceful: battery/packages are shown only if detected.
- 📦 Install in one line: `cargo install --git https://github.com/<you>/cowfetch`.

## Install

```bash
git clone https://github.com/ayaytst3-boop/cowfetch.git
cd cowfetch
./install.sh          # 99% works
# or
bash install.sh       # works always

