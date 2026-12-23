/* C interface to WriteThen's core (ffi/src/lib.rs holds the documentation). */
#ifndef WRITETHEN_H
#define WRITETHEN_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* QuickDraw's style bits, as the measuring functions get them. */
enum {
    WT_BOLD = 1,
    WT_ITALIC = 2,
    WT_UNDERLINE = 4,
    WT_OUTLINE = 8,
    WT_SHADOW = 16,
    WT_CONDENSE = 32,
    WT_EXTEND = 64,
};

typedef struct WtMetrics {
    void *context;
    /* The width of one character (a Unicode scalar value), in points. */
    double (*advance)(void *context, const char *font, uint16_t size, uint8_t style, uint32_t c);
    /* How far the font reaches above and below the baseline, in points. */
    void (*vertical)(void *context, const char *font, uint16_t size, uint8_t style,
                     double *ascent, double *descent);
} WtMetrics;

typedef struct WtSession WtSession;

WtSession *wt_session_new(WtMetrics metrics);
/* NULL if the bytes are not a WriteNow 4 document. */
WtSession *wt_session_open(const uint8_t *data, size_t len, WtMetrics metrics);
void wt_session_free(WtSession *session);

void wt_type(WtSession *session, const char *text);
/* Key names as the lab harness logs them: "Left", "shift+Right", "alt+z" (alt = Command,
   super = Option). 0, or -1 for a key the core does not know. */
int32_t wt_key(WtSession *session, const char *key);
/* Points from the paper's left edge and from the top of the text. */
void wt_click(WtSession *session, double x, double y, uint8_t count);
void wt_extend(WtSession *session, double x, double y);

/* Strings for the caller; give them back with wt_string_free. */
char *wt_undo_item(WtSession *session);
char *wt_view_json(WtSession *session);
void wt_string_free(char *s);

/* The document as WriteNow 4 bytes; give them back with wt_bytes_free. */
uint8_t *wt_save(WtSession *session, size_t *len);
void wt_bytes_free(uint8_t *bytes, size_t len);

#ifdef __cplusplus
}
#endif

#endif
