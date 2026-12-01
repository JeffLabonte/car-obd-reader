# car-obd-reader

Receive-only OBD-II/CAN monitor for inspecting vehicle traffic while reverse engineering CAN messages. The project is in an early alpha and must not be used to transmit commands to a vehicle.

## Status

The current alpha contains:

- A Rust transport/domain core with deterministic frame and ELM response parsing.
- A pluggable byte transport boundary for USB serial and Bluetooth ELM devices.
- An initial Qt 6/QML monitoring shell, enabled with the `qt-ui` Cargo feature.
- Mock-friendly tests that do not require a connected vehicle.

## Development

Install Rust 1.94 or newer, Cargo, `just`, and Qt 6. The canonical setup and check commands are:

```sh
just setup
just check
just run
```

Run the Qt 6 shell with:

```sh
just qt
```

The Qt build uses CXX-Qt 0.10 and discovers the system Qt installation. Linux, Windows, and macOS builds are intended; platform-specific Qt and device-driver setup is documented as the adapters mature.

See [Rust for Python developers](docs/rust-for-python-devs.md) for the project-oriented Rust crash course.

## ELM devices

USB ELM devices normally appear as serial devices. Bluetooth ELM devices generally expose a Bluetooth serial profile. Pair the device using the operating system first, then select the resulting serial endpoint in the application. Device access must use normal user permissions; do not run the application as root or Administrator.

On Linux, add the current user to the group required by the device node, commonly `dialout` or `uucp` for USB serial adapters:

```sh
just linux-permissions
```

Use only groups that exist on the target distribution, then log out and back in, or start a new login session, before testing access. The exact group and device path depend on the adapter and distribution. Bluetooth pairing and serial-profile permissions are likewise managed by the operating system; the application does not require root or Administrator access.

## License

GPLv3-only. See [LICENSE](LICENSE).
