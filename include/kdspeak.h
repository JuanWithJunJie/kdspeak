/* KDSpeak C ABI. MIT license, same as the rest of the crate.
 *
 * Ownership:
 * - kdspeak_new returns a handle that must be freed with kdspeak_free.
 * - kdspeak_synthesize writes a WAV buffer that must be freed with
 *   kdspeak_free_bytes, using the same pointer and length.
 * - Strings are UTF-8 and NUL-terminated.
 */

#ifndef KDSPEAK_H
#define KDSPEAK_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct KdspeakHandle KdspeakHandle;

KdspeakHandle *kdspeak_new(const uint8_t *model, size_t model_len, const char *config);
void kdspeak_free(KdspeakHandle *handle);
const char *kdspeak_last_error(const KdspeakHandle *handle);
uint32_t kdspeak_sample_rate(const KdspeakHandle *handle);
void kdspeak_set_speed(KdspeakHandle *handle, float speed);
void kdspeak_set_volume(KdspeakHandle *handle, float volume);
void kdspeak_set_pitch(KdspeakHandle *handle, float pitch);
int kdspeak_add_word(KdspeakHandle *handle, const char *word, const char *sinhala);
int kdspeak_synthesize(KdspeakHandle *handle, const char *text, uint8_t **wav, size_t *wav_len);
void kdspeak_free_bytes(uint8_t *wav, size_t wav_len);

#ifdef __cplusplus
}
#endif

#endif
