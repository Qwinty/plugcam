#pragma once

#include "internal.h"

namespace plugcam_mf {

// Validates the activation attributes, fail-closed (E_INVALIDARG), then builds the source.
// Session 0 is the Frame Server, the only process that may create the Global\ section. Any other
// session is the activation probe run inside the app's own process: it gets a working source
// with no mapping, which streams black, and never calls CreateFileMappingW.
HRESULT ActivateSource(IMFAttributes& attributes, DWORD session_id, IMFMediaSourceEx** source);

// An IMFActivate over a stock attribute store whose ActivateObject calls ActivateSource.
HRESULT CreateActivate(IMFActivate** activate);

}  // namespace plugcam_mf
