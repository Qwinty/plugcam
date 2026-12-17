#pragma once

#include "internal.h"

namespace plugcam_mf {

// Creates the camera source. `header` is the mapped IPC section; null makes a source that streams
// black and writes nothing, which is what a Session-1 activation probe gets.
HRESULT CreateMediaSource(std::shared_ptr<PlugcamMfHeader> header, IMFMediaSourceEx** source) noexcept;

}  // namespace plugcam_mf
