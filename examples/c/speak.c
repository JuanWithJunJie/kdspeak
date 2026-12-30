/* Load a voice and write a WAV.
 *
 *   cargo build --release
 *   cc -I include examples/c/speak.c -L target/release -lkdspeak -o speak
 *   LD_LIBRARY_PATH=target/release ./speak voice.onnx voice.onnx.json "ආයුබෝවන්" out.wav
 */
#include "kdspeak.h"

#include <stdio.h>
#include <stdlib.h>

static char *read_file(const char *path, size_t *len) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        return NULL;
    }
    if (fseek(file, 0, SEEK_END) != 0) {
        fclose(file);
        return NULL;
    }
    long size = ftell(file);
    if (size < 0) {
        fclose(file);
        return NULL;
    }
    rewind(file);
    char *buf = malloc((size_t)size + 1);
    if (!buf) {
        fclose(file);
        return NULL;
    }
    if (fread(buf, 1, (size_t)size, file) != (size_t)size) {
        free(buf);
        fclose(file);
        return NULL;
    }
    fclose(file);
    buf[size] = 0;
    *len = (size_t)size;
    return buf;
}

int main(int argc, char **argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: speak MODEL CONFIG TEXT OUT.wav\n");
        return 1;
    }
    size_t model_len = 0, config_len = 0;
    char *model = read_file(argv[1], &model_len);
    char *config = read_file(argv[2], &config_len);
    if (!model || !config) {
        fprintf(stderr, "could not read the voice files\n");
        free(model);
        free(config);
        return 1;
    }
    KdspeakHandle *tts = kdspeak_new((const uint8_t *)model, model_len, config);
    free(model);
    free(config);
    if (!tts) {
        fprintf(stderr, "could not load the voice\n");
        return 1;
    }
    kdspeak_set_speed(tts, 1.0f);
    kdspeak_set_volume(tts, 1.0f);
    uint8_t *wav = NULL;
    size_t wav_len = 0;
    if (kdspeak_synthesize(tts, argv[3], &wav, &wav_len) != 0) {
        const char *error = kdspeak_last_error(tts);
        fprintf(stderr, "%s\n", error ? error : "synthesis failed");
        kdspeak_free(tts);
        return 1;
    }
    FILE *out = fopen(argv[4], "wb");
    if (!out || fwrite(wav, 1, wav_len, out) != wav_len) {
        fprintf(stderr, "could not write %s\n", argv[4]);
        kdspeak_free_bytes(wav, wav_len);
        kdspeak_free(tts);
        if (out) {
            fclose(out);
        }
        return 1;
    }
    fclose(out);
    kdspeak_free_bytes(wav, wav_len);
    kdspeak_free(tts);
    return 0;
}
