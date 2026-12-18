# Contoso Log Shipper

PSM demonstration code. Contoso is fictitious; this repository exists so Product Security Manager (PSM) can read its tags, lock file, security folder, and alerts in a demo. It holds no secrets and is not used in production.

A small Rust program that reads audit events as JSON lines, stamps them, and writes them for Contoso's log store.

```
cargo build --release
```

Dependencies are pinned in `Cargo.lock`.
