#pragma once

#include <string>
#include <string_view>

namespace plugcam_mf {

// True only for the canonical string of an account SID: S-1-5-21-... (local or domain) or
// S-1-12-1-... (Entra ID). Rejects Everyone, groups, aliases, and anything SDDL could misread.
bool IsValidOwnerSid(std::wstring_view sid);

// prefix + lowercase hex SHA-256 of the nonce's 32 ASCII bytes (see plugcam_mf_abi.h).
// Returns an empty string when the nonce is not 32 lowercase hex characters.
std::wstring BuildMapNameForNonce(std::wstring_view nonce, std::wstring_view prefix);

// True only when `name` is exactly Global\PlugcamMf_ + the digest of `nonce`. A name that
// carries the raw nonce, or a digest of another nonce, is rejected.
bool IsMapNameForNonce(std::wstring_view name, std::wstring_view nonce);

// The mapping DACL: SYSTEM and LocalService full access, the owner read and write.
// Returns an empty string when the owner SID is invalid, which the caller must treat as fatal.
std::wstring BuildMappingSddl(std::wstring_view owner_sid);

}  // namespace plugcam_mf
