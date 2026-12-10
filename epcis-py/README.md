# epcis-py (Python Bindings for `epcis-sdk`)

Native Python extension module built with [PyO3](https://pyo3.rs/) and [maturin](https://www.maturin.rs/), exposing zero-copy Rust EPC translation (`epcis-translate`) and EPCIS 2.0 canonical hashing (`epcis-hash`).

Note: `epcis-py` is excluded from the root Cargo workspace so `maturin` builds cleanly with Python's shared library linker configuration on every target.

## Local Build

```bash
cd epcis-py
maturin develop --release
python3 -c 'import epcis_sdk; print(epcis_sdk.urn_to_digital_link("urn:epc:id:sgtin:4012345.098765.12345", "https://id.gs1.org"))'
```
