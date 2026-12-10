# epcis-ffi

C ABI (`cdylib` / `staticlib`) bindings for `epcis-translate` and `epcis-hash`.

Include [`include/epcis_sdk.h`](include/epcis_sdk.h) and link against `libepcis_ffi` (`cargo build --release -p epcis-ffi`).
Every returned `char *` string must be freed with `epcis_string_free`; errors return `NULL` and populate `epcis_last_error()`.
