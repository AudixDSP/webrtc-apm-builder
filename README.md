# webrtc-apm-builder

Automated CI/CD build pipeline that compiles the complete WebRTC Audio Processing Module (APM) suite ([`sonora`](https://github.com/dignifiedquire/sonora) / `sonora-ffi`) into a clean, zero-dependency Windows 64-bit shared library (`webrtc_audio_processing.dll`), generates standard C/C++ headers (`webrtc_audio_processing.h`), and publishes versioned release archives.

---

## What This Builds

| Artifact | Format | Description |
|---|---|---|
| `webrtc_audio_processing.dll` | Windows x64 DLL | Standalone shared library — Full WebRTC APM C-FFI (zero external runtime dependencies) |
| `webrtc_audio_processing.lib` | MSVC Import Lib | Import library for MSVC / C/C++ linkers |
| `webrtc_audio_processing.h` | C Header | Complete C/C++ header generated via `cbindgen` |
| `webrtc-apm-windows-x64.zip` | Release Bundle | Standard zip format archive with clean directory structure |
| `SHA256SUMS.txt` | Checksums | SHA-256 checksum for verifying `webrtc-apm-windows-x64.zip` |

---

## Release Package Layout

Each release bundle contains a clean, non-redundant hierarchy:

```
webrtc-apm-windows-x64/
├── lib/
│   ├── webrtc_audio_processing.dll
│   └── webrtc_audio_processing.lib
├── include/
│   └── webrtc_audio_processing.h
└── README.md
```

---

## Audio Processing Suite Features

- **Acoustic Echo Cancellation (AEC3):**
  Full WebRTC AEC3 implementation ported from upstream WebRTC M145+. Analyzes far-end playback reference audio, estimates acoustic delay, and removes echoes and reverberations.
- **Noise Suppression (NS):**
  Multi-band Wiener filter noise reduction with configurable aggressiveness levels (`Low`, `Moderate`, `High`, `VeryHigh`).
- **Automatic Gain Control (AGC2):**
  Dual-stage gain controller featuring fixed digital gain, an adaptive digital gain controller driven by an RNN-based Voice Activity Detector (VAD), and a digital peak limiter.
- **High-Pass Filter (HPF):**
  Removes DC offset and low-frequency rumble, stabilizing adaptive filters.
- **Pre-Amplifier & Capture Level Adjustment:**
  Configurable fixed gain scaling and pre/post analog/digital gain factor adjustment.
- **Dual Stream Formats:**
  Supports float32 planar buffers (`wap_process_stream_f32`, `wap_process_reverse_stream_f32`) and interleaved 16-bit PCM integer buffers (`wap_process_stream_i16`, `wap_process_reverse_stream_i16`).
- **Zero Allocations on Audio Thread:**
  Pre-allocated internal state ensures 0 heap allocations during active streaming, guaranteeing deterministic, real-time audio thread safety.

---

## C-API Reference (`webrtc_audio_processing.h`)

### Core Types & Structs

```c
typedef struct WapAudioProcessing WapAudioProcessing;

typedef struct WapConfig {
    int32_t pipeline_maximum_internal_processing_rate;
    bool pipeline_multi_channel_render;
    bool pipeline_multi_channel_capture;
    WapDownmixMethod pipeline_capture_downmix_method;
    bool high_pass_filter_enabled;
    bool high_pass_filter_apply_in_full_band;
    bool echo_canceller_enabled;
    bool echo_canceller_enforce_high_pass_filtering;
    bool noise_suppression_enabled;
    WapNoiseSuppressionLevel noise_suppression_level;
    bool gain_controller2_enabled;
    float gain_controller2_fixed_digital_gain_db;
    bool gain_controller2_adaptive_digital_enabled;
} WapConfig;

typedef struct WapStreamConfig {
    int32_t sample_rate_hz;
    int32_t num_channels;
} WapStreamConfig;
```

### Core Functions

| Function Signature | Description |
|---|---|
| `wap_create(void)` | Creates engine with default configuration |
| `wap_create_with_config(WapConfig)` | Creates engine with customized configuration |
| `wap_destroy(WapAudioProcessing *)` | Releases engine and all allocated resources |
| `wap_config_default(void)` | Returns default configuration struct |
| `wap_apply_config(apm, config)` | Applies runtime configuration updates |
| `wap_initialize(apm, in, out, rev_in, rev_out)` | Configures sample rates and channel counts |
| `wap_process_stream_f32(apm, src, in, out, dest)` | Processes 10ms near-end mic frame (float32 planar) |
| `wap_process_reverse_stream_f32(apm, src, in, out, dest)` | Analyzes 10ms far-end render frame (float32 planar) |

---

## Usage Example (C / C++)

```c
#include "webrtc_audio_processing.h"

// 1. Configure APM suite
WapConfig config = wap_config_default();
config.echo_canceller_enabled = true;
config.noise_suppression_enabled = true;
config.gain_controller2_enabled = true;

WapAudioProcessing *apm = wap_create_with_config(config);

// 2. Initialize 48kHz mono streams
WapStreamConfig stream = { .sample_rate_hz = 48000, .num_channels = 1 };
wap_initialize(apm, stream, stream, stream, stream);

// 3. Process 10ms frame (480 samples @ 48kHz)
float frame[480];
const float *in_ptrs[1] = { frame };
float *out_ptrs[1] = { frame };
wap_process_stream_f32(apm, in_ptrs, stream, stream, out_ptrs);

// 4. Destroy
wap_destroy(apm);
```

---

## Triggering a Release

### Via GitHub Actions UI

1. Go to **Actions → Release WebRTC Audio Processing Bundle → Run workflow**
2. Enter a version tag (e.g. `v1.0.0`)
3. Click **Run workflow**

### Via Git Tag Push

```bash
git tag v1.0.0
git push origin v1.0.0
```

---

## Upstream & Releases

- **Releases:** [AudixDSP/webrtc-apm-builder Releases](https://github.com/AudixDSP/webrtc-apm-builder/releases)
- **Upstream Engine:** [Sonora (WebRTC Audio Processing M145+ in Rust)](https://github.com/dignifiedquire/sonora)
- **Upstream License:** 3-Clause BSD License

## License

Build scripts, FFI wrapper, and CI workflows in this repository are licensed under the [MIT License](./LICENSE).  
Upstream WebRTC APM / Sonora retain their original **BSD-3-Clause / MIT / Apache-2.0** licenses.
