#pragma once

// Implements every IMFAttributes method of a COM class by forwarding to an inner IMFAttributes,
// for classes (IMFActivate, IMFStreamDescriptor) that must add behavior on top of a stock store.
#define PLUGCAM_FORWARD_ATTRIBUTES(target)                                                          \
    HRESULT STDMETHODCALLTYPE GetItem(REFGUID key, PROPVARIANT* value) override {                    \
        return (target)->GetItem(key, value);                                                        \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetItemType(REFGUID key, MF_ATTRIBUTE_TYPE* type) override {           \
        return (target)->GetItemType(key, type);                                                     \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE CompareItem(REFGUID key, REFPROPVARIANT value, BOOL* same) override {  \
        return (target)->CompareItem(key, value, same);                                              \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE Compare(IMFAttributes* other, MF_ATTRIBUTES_MATCH_TYPE type,           \
                                      BOOL* same) override {                                         \
        return (target)->Compare(other, type, same);                                                 \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetUINT32(REFGUID key, UINT32* value) override {                       \
        return (target)->GetUINT32(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetUINT64(REFGUID key, UINT64* value) override {                       \
        return (target)->GetUINT64(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetDouble(REFGUID key, double* value) override {                       \
        return (target)->GetDouble(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetGUID(REFGUID key, GUID* value) override {                           \
        return (target)->GetGUID(key, value);                                                        \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetStringLength(REFGUID key, UINT32* length) override {                \
        return (target)->GetStringLength(key, length);                                               \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetString(REFGUID key, LPWSTR text, UINT32 size, UINT32* length)       \
        override {                                                                                   \
        return (target)->GetString(key, text, size, length);                                         \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetAllocatedString(REFGUID key, LPWSTR* text, UINT32* length)          \
        override {                                                                                   \
        return (target)->GetAllocatedString(key, text, length);                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetBlobSize(REFGUID key, UINT32* size) override {                      \
        return (target)->GetBlobSize(key, size);                                                     \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetBlob(REFGUID key, UINT8* data, UINT32 size, UINT32* used)           \
        override {                                                                                   \
        return (target)->GetBlob(key, data, size, used);                                             \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetAllocatedBlob(REFGUID key, UINT8** data, UINT32* size) override {   \
        return (target)->GetAllocatedBlob(key, data, size);                                          \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE GetUnknown(REFGUID key, REFIID iid, LPVOID* out) override {            \
        return (target)->GetUnknown(key, iid, out);                                                  \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetItem(REFGUID key, REFPROPVARIANT value) override {                  \
        return (target)->SetItem(key, value);                                                        \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE DeleteItem(REFGUID key) override { return (target)->DeleteItem(key); } \
    HRESULT STDMETHODCALLTYPE DeleteAllItems() override { return (target)->DeleteAllItems(); }       \
    HRESULT STDMETHODCALLTYPE SetUINT32(REFGUID key, UINT32 value) override {                        \
        return (target)->SetUINT32(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetUINT64(REFGUID key, UINT64 value) override {                        \
        return (target)->SetUINT64(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetDouble(REFGUID key, double value) override {                        \
        return (target)->SetDouble(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetGUID(REFGUID key, REFGUID value) override {                         \
        return (target)->SetGUID(key, value);                                                        \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetString(REFGUID key, LPCWSTR value) override {                       \
        return (target)->SetString(key, value);                                                      \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetBlob(REFGUID key, const UINT8* data, UINT32 size) override {        \
        return (target)->SetBlob(key, data, size);                                                   \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE SetUnknown(REFGUID key, IUnknown* value) override {                    \
        return (target)->SetUnknown(key, value);                                                     \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE LockStore() override { return (target)->LockStore(); }                 \
    HRESULT STDMETHODCALLTYPE UnlockStore() override { return (target)->UnlockStore(); }             \
    HRESULT STDMETHODCALLTYPE GetCount(UINT32* count) override { return (target)->GetCount(count); } \
    HRESULT STDMETHODCALLTYPE GetItemByIndex(UINT32 index, GUID* key, PROPVARIANT* value) override { \
        return (target)->GetItemByIndex(index, key, value);                                          \
    }                                                                                                \
    HRESULT STDMETHODCALLTYPE CopyAllItems(IMFAttributes* destination) override {                    \
        return (target)->CopyAllItems(destination);                                                  \
    }
