#include "security.h"

#include "plugcam_mf_abi.h"

#include <windows.h>
#include <bcrypt.h>
#include <sddl.h>

#include <memory>

namespace plugcam_mf {
namespace {

struct LocalFreeDeleter {
    void operator()(void* value) const noexcept { LocalFree(value); }
};

constexpr size_t kMaxSidChars = 184;  // The longest SID string, 15 sub-authorities.

}  // namespace

bool IsValidOwnerSid(std::wstring_view sid) {
    if (sid.size() < 8 || sid.size() > kMaxSidChars || !sid.starts_with(L"S-1-")) return false;
    for (const wchar_t ch : sid) {
        if (ch != L'S' && ch != L'-' && (ch < L'0' || ch > L'9')) return false;
    }

    const std::wstring input(sid);
    PSID raw = nullptr;
    if (!ConvertStringSidToSidW(input.c_str(), &raw)) return false;
    const std::unique_ptr<void, LocalFreeDeleter> parsed(raw);

    // Round-trip so leading zeros and other non-canonical spellings never reach the DACL.
    LPWSTR text = nullptr;
    if (!ConvertSidToStringSidW(parsed.get(), &text)) return false;
    const std::unique_ptr<wchar_t, LocalFreeDeleter> canonical(text);
    if (sid != canonical.get()) return false;

    const auto* authority = GetSidIdentifierAuthority(parsed.get());
    const UCHAR count = *GetSidSubAuthorityCount(parsed.get());
    if (count < 5) return false;
    const DWORD first = *GetSidSubAuthority(parsed.get(), 0);
    const auto& value = authority->Value;
    const bool prefix_zero = value[0] == 0 && value[1] == 0 && value[2] == 0 && value[3] == 0 &&
                             value[4] == 0;
    return prefix_zero && ((value[5] == 5 && first == 21) || (value[5] == 12 && first == 1));
}

std::wstring BuildMapNameForNonce(std::wstring_view nonce, std::wstring_view prefix) {
    if (!IsLowerHexNonce(nonce)) return {};
    uint8_t ascii[kNonceLength];
    for (size_t i = 0; i < kNonceLength; ++i) ascii[i] = static_cast<uint8_t>(nonce[i]);
    uint8_t digest[32];
    if (BCryptHash(BCRYPT_SHA256_ALG_HANDLE, nullptr, 0, ascii, sizeof(ascii), digest, sizeof(digest)) != 0) {
        return {};
    }
    constexpr wchar_t hex[] = L"0123456789abcdef";
    std::wstring name(prefix);
    for (const uint8_t byte : digest) {
        name += hex[byte >> 4];
        name += hex[byte & 15];
    }
    return name;
}

bool IsMapNameForNonce(std::wstring_view name, std::wstring_view nonce) {
    const std::wstring expected = BuildMapNameForNonce(nonce, kMappingPrefix);
    if (expected.empty() || name.size() != expected.size()) return false;
    wchar_t difference = 0;
    for (size_t i = 0; i < expected.size(); ++i) difference |= static_cast<wchar_t>(name[i] ^ expected[i]);
    return difference == 0;
}

std::wstring BuildMappingSddl(std::wstring_view owner_sid) {
    if (!IsValidOwnerSid(owner_sid)) return {};
    std::wstring sddl = L"D:P(A;;GA;;;SY)(A;;GA;;;LS)(A;;GRGW;;;";
    sddl.append(owner_sid);
    sddl += L')';
    return sddl;
}

}  // namespace plugcam_mf
