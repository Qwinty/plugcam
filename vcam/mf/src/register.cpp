#include "internal.h"

#include <array>
#include <cwchar>
#include <string>

namespace plugcam_mf {
namespace {

struct RegKeyCloser {
    void operator()(HKEY key) const noexcept { RegCloseKey(key); }
};
using RegKey = std::unique_ptr<std::remove_pointer_t<HKEY>, RegKeyCloser>;

std::wstring ClsidKey() {
    return std::wstring(L"SOFTWARE\\Classes\\CLSID\\") + kClsidString;
}

LSTATUS SetString(HKEY key, const wchar_t* name, const wchar_t* data) {
    const auto bytes = static_cast<DWORD>((wcslen(data) + 1) * sizeof(wchar_t));
    return RegSetValueExW(key, name, 0, REG_SZ, reinterpret_cast<const BYTE*>(data), bytes);
}

LSTATUS RegisterServer(const wchar_t* path) {
    HKEY raw_clsid = nullptr;
    const auto key = ClsidKey();
    LSTATUS result = RegCreateKeyExW(HKEY_LOCAL_MACHINE, key.c_str(), 0, nullptr, 0, KEY_WRITE, nullptr,
                                     &raw_clsid, nullptr);
    if (result != ERROR_SUCCESS) return result;
    const RegKey clsid(raw_clsid);
    result = SetString(clsid.get(), nullptr, kFriendlyName);
    if (result != ERROR_SUCCESS) return result;

    HKEY raw_server = nullptr;
    result = RegCreateKeyExW(clsid.get(), L"InprocServer32", 0, nullptr, 0, KEY_SET_VALUE, nullptr,
                             &raw_server, nullptr);
    if (result != ERROR_SUCCESS) return result;
    const RegKey server(raw_server);
    result = SetString(server.get(), nullptr, path);
    if (result != ERROR_SUCCESS) return result;
    return SetString(server.get(), L"ThreadingModel", L"Both");
}

}  // namespace
}  // namespace plugcam_mf

STDAPI DllRegisterServer() {
    HMODULE self = nullptr;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                            reinterpret_cast<LPCWSTR>(&DllRegisterServer), &self)) {
        return HRESULT_FROM_WIN32(GetLastError());
    }
    std::array<wchar_t, 32768> path{};
    const DWORD length = GetModuleFileNameW(self, path.data(), static_cast<DWORD>(path.size()));
    if (length == 0) return HRESULT_FROM_WIN32(GetLastError());
    if (length >= path.size()) return HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER);
    try {
        return HRESULT_FROM_WIN32(plugcam_mf::RegisterServer(path.data()));
    } catch (const std::bad_alloc&) {
        return E_OUTOFMEMORY;
    }
}

STDAPI DllUnregisterServer() {
    try {
        const auto key = plugcam_mf::ClsidKey();
        const LSTATUS result = RegDeleteTreeW(HKEY_LOCAL_MACHINE, key.c_str());
        return result == ERROR_FILE_NOT_FOUND || result == ERROR_PATH_NOT_FOUND ? S_OK
                                                                                 : HRESULT_FROM_WIN32(result);
    } catch (const std::bad_alloc&) {
        return E_OUTOFMEMORY;
    }
}
