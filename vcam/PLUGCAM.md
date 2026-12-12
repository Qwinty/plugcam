# Plugcam fork of Softcam

Upstream: https://github.com/tshino/softcam (MIT), added with
`git subtree add --prefix vcam https://github.com/tshino/softcam.git main --squash`
at upstream commit `5113173`. Pull updates with `git subtree pull` and re-check the list below.

## Changes

| File | Change | Why |
| --- | --- | --- |
| `src/softcam/softcam.cpp` | camera name `Plugcam Camera`, CLSID `{518D4949-2206-4A92-B74A-6CF1C7348605}` | must not collide with other Softcam-based cameras |
| `src/softcamcore/FrameBuffer.cpp` | mutex / shared memory `Plugcam Camera/NamedMutex`, `Plugcam Camera/SharedMemory` | same |
| `src/softcamcore/DShowSoftcam.cpp` | debug filter and pin names | same |
| `src/softcamcore/DShowSoftcam.cpp` | with `framerate = 0`, samples are stamped with the real stream time | upstream advances timestamps by a fixed 1/60 s, so a 30 fps live source runs at 0.5x clock speed and renderers can pile up latency |
| `src/softcamcore/DShowSoftcam.cpp` | skips clearing a live sample when the DIB fills it exactly with no row padding, clears padded or oversized live samples and the black fallback, and clears the tail after copying a saved frame | saves a full-frame write on the common path and keeps all bytes initialized |
| `src/softcamcore/FrameBuffer.cpp`, `src/softcamcore/DShowSoftcam.cpp` | `FrameBuffer::peek` reads the header without holding the mapping or starting watchdogs; `FrameBuffer::openMatching` validates activity and size under the mutex before starting watchdogs or updating receiver state; `Softcam` caches the mapping only while `State_Running` (serialized with `pStateLock()`, releasing on `Pause()`/`Stop()`/`OnThreadDestroy()`) and guards `m_screenshot` | stops idle, paused, or size-mismatched DirectShow filters from blocking camera resize/recreate or falsely marking a resized camera connected |
| `src/softcamcore/SenderAPI.cpp` | caches the framerate and first-frame state on the sender and keeps pacing outside the shared mutex | `SendFrame` takes the named mutex once, when writing the frame |
| `src/softcamcore/FrameBuffer.h`, `src/softcamcore/Watchdog.cpp` | 100 ms heartbeat and monitor intervals with a private quit event per worker and the existing 500 ms timeout | reduces idle wakeups and lets release interrupt the wait while preserving the shared memory protocol |
| `src/softcamcore/Misc.cpp` | reuses a high-resolution waitable timer per calling thread, with the multimedia timer path as a fallback | avoids allocating a timer and event on each sleep and keeps concurrent sleeps independent |
| `src/softcam/softcam.vcxproj` (+ `_vs2019`) | output `plugcam_cam.dll`; quoted paths in the post-build copy | the project folder has a space in its path |

## Build and register (development)

```powershell
scripts\vcam-build.ps1      # vcam\dist\bin\{x64,Win32}\plugcam_cam.dll
scripts\vcam-register.ps1   # UAC prompt; -Unregister to remove
```
