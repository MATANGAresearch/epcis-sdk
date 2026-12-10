#ifndef EPCIS_SDK_H
#define EPCIS_SDK_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Frees a string returned by any `epcis_*` function in this library.
 * Passing NULL is a safe no-op.
 */
void epcis_string_free(char *ptr);

/**
 * Returns a thread-local NUL-terminated error message for the last failed call
 * on the calling thread, or NULL if the previous call succeeded.
 * Do NOT pass this pointer to `epcis_string_free`.
 */
const char *epcis_last_error(void);

/**
 * Translates an EPC URN (e.g. `urn:epc:id:sgtin:...`) to a GS1 Digital Link URL.
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error (see `epcis_last_error`).
 */
char *epcis_urn_to_digital_link(const char *urn, const char *base_url);

/**
 * Translates a GS1 Digital Link URL to an EPC URN using `prefix_len`.
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error.
 */
char *epcis_digital_link_to_urn(const char *dl, size_t prefix_len);

/**
 * Decodes a 24-character hex GS1 TDS 96-bit RFID EPC tag payload to an EPC URN.
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error.
 */
char *epcis_tds96_hex_to_urn(const char *hex);

/**
 * Parses a GS1 Element String (parenthesized HRI or raw FNC1 `\x1D` payload) into an EPC URN.
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error.
 */
char *epcis_element_string_to_urn(const char *element_string, size_t prefix_len);

/**
 * Generates newline-delimited canonical `ni:///...` event hashes from a JSON/JSON-LD payload.
 * `cbv_version` (NULL/"" -> "CBV2.0", or "1.2"/"2.0"/"2.1") and
 * `algorithm` (NULL/"" -> "sha-256", or "sha-224", "sha-384", "sha-512", "sha3-256", "sha3-384", "sha3-512").
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error.
 */
char *epcis_hash_json_events(const char *json, const char *cbv_version, const char *algorithm);

/**
 * Generates newline-delimited canonical `ni:///...` event hashes from an XML payload using O(1) streaming.
 * `cbv_version` and `algorithm` follow the same defaults as `epcis_hash_json_events`.
 * Caller owns the returned string and must release it with `epcis_string_free`.
 * Returns NULL on error.
 */
char *epcis_hash_xml_events(const char *xml, const char *cbv_version, const char *algorithm);

#ifdef __cplusplus
}
#endif

#endif /* EPCIS_SDK_H */
