# `epcis-cli`

A command line utility for working with GS1 EPCIS 2.0 events. It supports generating canonical pre-hashes and `ni:///...` hashes (SHA-2 / SHA-3 across CBV 1.2, 2.0, 2.1), validating documents, and translating GS1 visibility keys between EPC URNs, Digital Links, GS1 Element Strings, and 96-bit UHF RFID TDS hex.

---

## Installation

To compile and install the CLI tool locally from the workspace:

```bash
cargo install --path .
```

---

## Usage

```text
Usage: epcis-cli [OPTIONS] [FILE]

Arguments:
  [FILE]  File path to parse (use "-" or omit to read from standard input)

Options:
  -p, --prehash                   Print the canonical pre-hash string instead of the hash URN
  -e, --enforce-format <FORMAT>   Force input format: "json" or "xml"
  -t, --translate <KEY>           Translate an EPC URN, Digital Link, TDS-96 hex, or Element String
      --to-rfid                   Convert translated key to 24-hex GS1 TDS-96 RFID tag
      --filter <FILTER>           3-bit RFID filter value (0..=7) used with --to-rfid [default: 0]
      --to-element-string         Convert translated key to parenthesized GS1 Element String
      --validate                  Validate EPCIS 2.0 document schema and normative rules
  -l, --prefix-len <LEN>          Company prefix length for DL/Element String parsing [default: 7]
      --cbv-1-2                   Use legacy CBV 1.2 rules (omits user extensions from hashing)
      --cbv-version <VER>         Select CBV version: "1.2", "2.0", or "2.1"
      --algorithm <ALGO>          Digest algorithm (sha-224, sha-256, sha-384, sha-512, sha3-256, sha3-384, sha3-512) [default: sha-256]
      --base-url <URL>            Base URL for Digital Link translation [default: https://id.gs1.org]
  -h, --help                      Print help
  -V, --version                   Print version
```

---

## Examples

### 1. Translate GS1 Identifiers

* **URN to Digital Link**:
  ```bash
  epcis-cli --translate "urn:epc:id:sgtin:4012345.098765.12345"
  # Output: https://id.gs1.org/01/04012345987652/21/12345
  ```

* **Digital Link to URN** (using default company prefix length of 7):
  ```bash
  epcis-cli --translate "https://id.gs1.org/01/04012345987652/21/12345"
  # Output: urn:epc:id:sgtin:4012345.098765.12345
  ```

* **Digital Link to URN** (specifying custom company prefix length of 10):
  ```bash
  epcis-cli -l 10 --translate "https://id.gs1.org/01/04012345678901/21/12345"
  # Output: urn:epc:id:sgtin:4012345678.90.12345
  ```

* **URN to 96-bit UHF RFID TDS Hex & Back**:
  ```bash
  epcis-cli --translate "urn:epc:id:sgtin:4012345.098765.12345" --to-rfid --filter 3
  ```

* **GS1 Element String (Barcode HRI / FNC1) to URN**:
  ```bash
  epcis-cli --translate "(01)04012345987652(21)12345"
  # Output: urn:epc:id:sgtin:4012345.098765.12345
  ```

* **Validate Document & Hash with CBV 2.1 + SHA3-256**:
  ```bash
  epcis-cli --validate document.jsonld
  epcis-cli --cbv-version 2.1 --algorithm sha3-256 document.xml
  ```

---

### 2. Generate Canonical Pre-hashes

* **From JSON-LD Document**:
  ```bash
  epcis-cli -p document.jsonld
  ```

* **From XML Document piped through Stdin**:
  ```bash
  cat document.xml | epcis-cli -p
  ```

---

### 3. Generate SHA-256 Hash URNs

* **From any EPCIS document**:
  ```bash
  epcis-cli document.xml
  # Output URN: ni:///sha-256;...
  ```
