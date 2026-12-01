# Rust crash course for Python developers

This project uses Rust for the testable application and transport core. The Qt/QML layer is optional; the core should remain usable without a graphical session or connected hardware.

## The mental model

Rust is compiled, statically typed, and memory-safe without a garbage collector. Most of the time, the compiler proves that references are valid and that mutable access is exclusive.

```rust
let name = String::from("ELM");
let length = name.len();
println!("{name}: {length}");
```

`let` bindings are immutable by default. Use `let mut` when a value changes. `String` owns UTF-8 text; `&str` is a borrowed string slice.

## Python-to-Rust translations

| Python | Rust |
| --- | --- |
| `None` | `Option<T>`: `Some(value)` or `None` |
| Exceptions | `Result<T, E>` for recoverable failures |
| `list[T]` | `Vec<T>` |
| `dict[K, V]` | `HashMap<K, V>` |
| `tuple` | `(T, U)` |
| Protocol/base class | `trait` |
| `dataclass(frozen=True)` | `struct` with no mutable fields |
| `isinstance` branches | `enum` plus `match` |
| `with`/context manager | an owning guard whose `Drop` releases the resource |

Use `Result` explicitly at boundaries:

```rust
fn open_device(path: &str) -> Result<Device, DeviceError> {
    let port = serialport::new(path, 115_200)
        .timeout(Duration::from_secs(2))
        .open()?;
    Ok(Device { port })
}
```

The `?` operator returns early with the error. Prefer meaningful error enums and `thiserror` over stringly typed errors.

## Ownership and borrowing

Every value has one owner. Passing a value usually moves it:

```rust
let bytes = vec![0x41, 0x0C];
consume(bytes);
// bytes is no longer available here
```

Borrow when the callee only needs temporary access:

```rust
fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |sum, byte| sum ^ byte)
}
```

Use `&mut T` for exclusive mutation. A function cannot hold an immutable borrow and mutate the same value at the same time. This restriction prevents data races and many lifetime bugs before the program runs.

## Structs, enums, and pattern matching

Use structs for data with named fields and enums for a closed set of states:

```rust
enum Connection {
    Disconnected,
    Connected { device: String },
}

match connection {
    Connection::Disconnected => println!("connect a device"),
    Connection::Connected { device } => println!("reading {device}"),
}
```

`match` must be exhaustive. This is useful for protocol states because adding a new state makes all affected code visible to the compiler.

## Traits and generics

Traits describe behaviour without requiring inheritance:

```rust
trait ByteTransport {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError>;
}
```

The project uses this boundary so real serial devices and deterministic in-memory test transports share the same session code.

## Iterators

Rust iterators are lazy and usually replace short list-comprehension pipelines:

```rust
let bytes: Vec<u8> = hex_tokens
    .iter()
    .map(|token| u8::from_str_radix(token, 16))
    .collect::<Result<_, _>>()?;
```

Use a `for` loop when it makes protocol state transitions clearer. KISS is preferable to a clever iterator chain.

## Testing and workflow

Run the standard workflow with `just`:

```sh
just setup       # fetch locked dependencies and check prerequisites
just check       # formatting, Clippy, and all tests
just test-one parses_standard_can_line
just coverage    # requires cargo-llvm-cov; enforces 95% library line coverage
just qt          # launch the Qt 6/QML shell
```

Keep protocol parsing independent from physical devices. Add deterministic byte fixtures and in-memory transports before relying on USB or Bluetooth hardware.
