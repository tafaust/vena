/* Native microphone capture and audio decoding. All samples stay in memory.
 * The callback is the sole writer until ma_device_stop/uninit returns. */
#define MINIAUDIO_IMPLEMENTATION
#define MA_NO_ENCODING
#define MA_NO_ENGINE
#define MA_NO_RESOURCE_MANAGER
#define MA_NO_NODE_GRAPH
#define MA_NO_GENERATION
#define MA_NO_NULL
#include "miniaudio.h"
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>

#define VENA_RING 32768

typedef struct {
    ma_context context;
    ma_device device;
    float ring[VENA_RING];
    atomic_size_t written;
    atomic_size_t read;
    atomic_int overflow;
} vena_mic;

static void on_capture(ma_device *d, void *output, const void *input, ma_uint32 count) {
    (void)output;
    vena_mic *m = d->pUserData;
    if (!input || !m) return;
    const float *src = input;
    size_t w = atomic_load_explicit(&m->written, memory_order_relaxed);
    size_t r = atomic_load_explicit(&m->read, memory_order_acquire);
    for (ma_uint32 i = 0; i < count; ++i) {
        if (w - r >= VENA_RING) {
            atomic_store_explicit(&m->overflow, 1, memory_order_release);
            break;
        }
        m->ring[w % VENA_RING] = src[i];
        w += 1;
    }
    atomic_store_explicit(&m->written, w, memory_order_release);
}

/* Open the default microphone and keep samples in a ring until close. */
int vena_mic_open(void **out) {
    *out = NULL;
#if defined(__APPLE__)
    const ma_backend backends[] = {ma_backend_coreaudio};
#elif defined(__linux__)
    const ma_backend backends[] = {ma_backend_pulseaudio, ma_backend_alsa};
#else
    return -2;
#endif
    for (size_t i = 0; i < sizeof(backends) / sizeof(backends[0]); ++i) {
        vena_mic *m = calloc(1, sizeof(*m));
        if (!m) return -5;
        atomic_init(&m->written, 0);
        atomic_init(&m->read, 0);
        atomic_init(&m->overflow, 0);
        ma_backend backend = backends[i];
        if (ma_context_init(&backend, 1, NULL, &m->context) != MA_SUCCESS) {
            free(m);
            continue;
        }
        ma_device_config cfg = ma_device_config_init(ma_device_type_capture);
        cfg.capture.format = ma_format_f32;
        cfg.capture.channels = 1;
        cfg.sampleRate = 16000;
        cfg.dataCallback = on_capture;
        cfg.pUserData = m;
        if (ma_device_init(&m->context, &cfg, &m->device) != MA_SUCCESS) {
            ma_context_uninit(&m->context);
            free(m);
            continue;
        }
        if (ma_device_start(&m->device) != MA_SUCCESS) {
            ma_device_uninit(&m->device);
            ma_context_uninit(&m->context);
            free(m);
            continue;
        }
        *out = m;
        return 0;
    }
    return -4;
}

int vena_mic_read(void *handle, float *dst, size_t cap, size_t *n) {
    *n = 0;
    vena_mic *m = handle;
    if (!m || !dst) return -1;
    if (atomic_load_explicit(&m->overflow, memory_order_acquire)) return -6;
    size_t w = atomic_load_explicit(&m->written, memory_order_acquire);
    size_t r = atomic_load_explicit(&m->read, memory_order_relaxed);
    size_t avail = w - r;
    size_t take = avail < cap ? avail : cap;
    for (size_t i = 0; i < take; ++i) dst[i] = m->ring[(r + i) % VENA_RING];
    atomic_store_explicit(&m->read, r + take, memory_order_release);
    *n = take;
    return 0;
}

void vena_mic_close(void *handle) {
    vena_mic *m = handle;
    if (!m) return;
    ma_device_stop(&m->device);
    ma_device_uninit(&m->device);
    ma_context_uninit(&m->context);
    free(m);
}

/* Convert WAV/FLAC/MP3 to 16 kHz mono float, rejecting longer inputs.
 * No disk copies, shell execution, or unbounded decoded allocation. */
int vena_decode(const char *file, float *out, size_t capacity, size_t *written) {
    *written = 0;
    ma_decoder decoder;
    ma_decoder_config cfg = ma_decoder_config_init(ma_format_f32, 1, 16000);
    if (ma_decoder_init_file(file, &cfg, &decoder) != MA_SUCCESS) return -1;
    ma_uint64 n = 0;
    ma_result result = ma_decoder_read_pcm_frames(&decoder, out, capacity, &n);
    if (result != MA_SUCCESS && result != MA_AT_END) {
        ma_decoder_uninit(&decoder);
        return -2;
    }
    float extra;
    ma_uint64 more = 0;
    if (n == capacity) {
        result = ma_decoder_read_pcm_frames(&decoder, &extra, 1, &more);
        if (result != MA_SUCCESS && result != MA_AT_END) {
            ma_decoder_uninit(&decoder);
            return -2;
        }
    }
    ma_decoder_uninit(&decoder);
    if (more != 0) return -3;
    *written = (size_t)n;
    return n >= 8000 ? 0 : -4;
}
