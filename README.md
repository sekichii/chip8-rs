# CHIP-8 Emulator

A CHIP-8 emulator written in Rust.

This was my first Rust project and was built to learn the language while exploring emulator development.

---

## Features

- Complete CHIP-8 CPU implementation
- Configurable instructions per second (IPS)
- Configurable target FPS
- Custom foreground/background colors
- Audio support
- Keyboard input
- Simple command-line interface

---

## Building

```bash
cargo build --release
```

---

## Running

```bash
cargo run --release -- -r roms/PONG.ch8
```

Or using the compiled executable:

```bash
chip8 -r path/to/rom.ch8
```

---

## Command Line

```
-r, --rom       Path to the ROM (required)
-i, --ips       Instructions per second
-f, --fps       Target FPS
-fg, --fg-col   Foreground color
-bg, --bg-col   Background color
```

---

## Screenshots

### IBM Logo Test

![IBM](screenshots/ibm.png)

### CLI

![CLI](screenshots/cli.png)

### Test ROM

![Tests](screenshots/tests.png)

---

## Why?

I built this project to:

- learn Rust
- learn emulator architecture
- get comfortable with bit manipulation
- understand fetch-decode-execute CPU loops

---

## License

MIT