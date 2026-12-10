/*
 * Drawing into the PSP's screen; see gfx.h. Shapes are drawn with soft edges: each pixel at an
 * edge is blended by how much of it the shape covers.
 */
#include <pspkernel.h>
#include <pspdisplay.h>
#include <pspge.h>
#include <string.h>
#include <math.h>

#include "gfx.h"

#define FRAME_PIXELS (BUF_W * SCR_H)
#define FRAME_BYTES (FRAME_PIXELS * 4)

static unsigned int *g_vram[2];
static int g_back;
static unsigned int *g_shown;
static unsigned int g_background[FRAME_PIXELS] __attribute__((aligned(64)));
static unsigned int *g_target;
static int g_to_background;

void gfx_init(void)
{
    unsigned int *base = (unsigned int *)sceGeEdramGetAddr();

    g_vram[0] = base;
    g_vram[1] = base + FRAME_PIXELS;
    memset(g_vram[0], 0, FRAME_BYTES);
    memset(g_vram[1], 0, FRAME_BYTES);
    sceKernelDcacheWritebackAll();
    sceDisplaySetMode(0, SCR_W, SCR_H);
    sceDisplaySetFrameBuf(g_vram[0], BUF_W, PSP_DISPLAY_PIXEL_FORMAT_8888, PSP_DISPLAY_SETBUF_NEXTFRAME);
    g_shown = g_vram[0];
    g_back = 1;
    g_target = g_vram[1];
}

void gfx_to_background(int on)
{
    g_to_background = on;
    g_target = on ? g_background : g_vram[g_back];
}

void gfx_begin(void)
{
    memcpy(g_vram[g_back], g_background, FRAME_BYTES);
    g_to_background = 0;
    g_target = g_vram[g_back];
}

void gfx_end(void)
{
    sceKernelDcacheWritebackAll();
    sceDisplaySetFrameBuf(g_vram[g_back], BUF_W, PSP_DISPLAY_PIXEL_FORMAT_8888, PSP_DISPLAY_SETBUF_NEXTFRAME);
    sceDisplayWaitVblankStart();
    g_shown = g_vram[g_back];
    g_back ^= 1;
    g_target = g_vram[g_back];
}

int gfx_save_bmp(const char *path)
{
    static unsigned char row[SCR_W * 3];
    unsigned char head[54];
    unsigned int size = 54 + sizeof(row) * SCR_H;
    SceUID fd;
    int x, y, ok = 1;

    memset(head, 0, sizeof(head));
    head[0] = 'B';
    head[1] = 'M';
    head[2] = size & 0xFF;
    head[3] = (size >> 8) & 0xFF;
    head[4] = (size >> 16) & 0xFF;
    head[10] = 54;
    head[14] = 40;
    head[18] = SCR_W & 0xFF;
    head[19] = SCR_W >> 8;
    head[22] = SCR_H & 0xFF;
    head[23] = SCR_H >> 8;
    head[26] = 1;
    head[28] = 24;
    fd = sceIoOpen(path, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_TRUNC, 0777);
    if (fd < 0)
        return -1;
    if (sceIoWrite(fd, head, sizeof(head)) != (int)sizeof(head))
        ok = 0;
    for (y = SCR_H - 1; y >= 0 && ok; y--) {
        const unsigned int *p = g_shown + y * BUF_W;
        for (x = 0; x < SCR_W; x++) {
            row[x * 3 + 0] = (p[x] >> 16) & 0xFF;
            row[x * 3 + 1] = (p[x] >> 8) & 0xFF;
            row[x * 3 + 2] = p[x] & 0xFF;
        }
        if (sceIoWrite(fd, row, sizeof(row)) != (int)sizeof(row))
            ok = 0;
    }
    sceIoClose(fd);
    return ok ? 0 : -1;
}

/* ---- pixels --------------------------------------------------------------------------------- */

void gfx_blend(int x, int y, color c, int alpha)
{
    unsigned int *p, d, rb, g;

    if (x < 0 || y < 0 || x >= SCR_W || y >= SCR_H || alpha <= 0)
        return;
    p = g_target + y * BUF_W + x;
    if (alpha >= 256) {
        *p = c;
        return;
    }
    d = *p;
    rb = (((c & 0xFF00FF) * alpha + (d & 0xFF00FF) * (256 - alpha)) >> 8) & 0xFF00FF;
    g = (((c & 0x00FF00) * alpha + (d & 0x00FF00) * (256 - alpha)) >> 8) & 0x00FF00;
    *p = 0xFF000000u | rb | g;
}

static void cover(int x, int y, color c, int alpha, float coverage)
{
    if (coverage <= 0.0f)
        return;
    if (coverage >= 1.0f)
        gfx_blend(x, y, c, alpha);
    else
        gfx_blend(x, y, c, (int)(alpha * coverage + 0.5f));
}

void gfx_clear(color c)
{
    int i;

    for (i = 0; i < FRAME_PIXELS; i++)
        g_target[i] = c;
}

void gfx_rect(int x, int y, int w, int h, color c, int alpha)
{
    int i, j;

    for (j = y; j < y + h; j++)
        for (i = x; i < x + w; i++)
            gfx_blend(i, j, c, alpha);
}

static float clampf(float v, float lo, float hi)
{
    return v < lo ? lo : v > hi ? hi : v;
}

/* ---- shapes --------------------------------------------------------------------------------- */

void gfx_round_rect(float x, float y, float w, float h, float r, color c, int alpha)
{
    float hw = w / 2, hh = h / 2, cx = x + hw, cy = y + hh;
    int px, py;

    for (py = (int)floorf(y); py < (int)ceilf(y + h); py++)
        for (px = (int)floorf(x); px < (int)ceilf(x + w); px++) {
            float qx = fabsf(px + 0.5f - cx) - (hw - r);
            float qy = fabsf(py + 0.5f - cy) - (hh - r);
            float d;

            if (qx > 0 && qy > 0)
                d = sqrtf(qx * qx + qy * qy) - r;
            else
                d = (qx > qy ? qx : qy) - r;
            cover(px, py, c, alpha, clampf(0.5f - d, 0, 1));
        }
}

void gfx_card(int x, int y, int w, int h)
{
    gfx_round_rect((float)x, (float)y, (float)w, (float)h, 10, C_WHITE, 18);
    gfx_round_rect((float)x + 1, (float)y + 1, (float)w - 2, (float)h - 2, 9, C_INK2, 256);
}

void gfx_circle(float cx, float cy, float r, color c, int alpha)
{
    int px, py;

    for (py = (int)floorf(cy - r - 1); py <= (int)ceilf(cy + r + 1); py++)
        for (px = (int)floorf(cx - r - 1); px <= (int)ceilf(cx + r + 1); px++) {
            float dx = px + 0.5f - cx, dy = py + 0.5f - cy;
            cover(px, py, c, alpha, clampf(r + 0.5f - sqrtf(dx * dx + dy * dy), 0, 1));
        }
}

void gfx_ring(float cx, float cy, float r, float width, color c, int alpha)
{
    gfx_arc(cx, cy, r, width, 0, 0, c, alpha);
}

void gfx_arc(float cx, float cy, float r, float width, float a0, float a1, color c, int alpha)
{
    float outer = r + width / 2 + 1;
    int whole = (a0 == a1), px, py;
    const float tau = 6.2831853f;

    while (!whole && a0 < 0) {
        a0 += tau;
        a1 += tau;
    }
    for (py = (int)floorf(cy - outer); py <= (int)ceilf(cy + outer); py++)
        for (px = (int)floorf(cx - outer); px <= (int)ceilf(cx + outer); px++) {
            float dx = px + 0.5f - cx, dy = py + 0.5f - cy;
            float d = fabsf(sqrtf(dx * dx + dy * dy) - r) - width / 2;

            if (d >= 0.5f)
                continue;
            if (!whole) {
                float a = atan2f(dy, dx);
                if (a < 0)
                    a += tau;
                if (a < a0)
                    a += tau;
                if (a > a1)
                    continue;
            }
            cover(px, py, c, alpha, clampf(0.5f - d, 0, 1));
        }
}

void gfx_line(float x0, float y0, float x1, float y1, float width, color c, int alpha)
{
    float vx = x1 - x0, vy = y1 - y0, len2 = vx * vx + vy * vy, pad = width / 2 + 1;
    int px, py;
    int lo_x = (int)floorf((x0 < x1 ? x0 : x1) - pad), hi_x = (int)ceilf((x0 > x1 ? x0 : x1) + pad);
    int lo_y = (int)floorf((y0 < y1 ? y0 : y1) - pad), hi_y = (int)ceilf((y0 > y1 ? y0 : y1) + pad);

    for (py = lo_y; py <= hi_y; py++)
        for (px = lo_x; px <= hi_x; px++) {
            float wx = px + 0.5f - x0, wy = py + 0.5f - y0;
            float t = len2 > 0 ? clampf((wx * vx + wy * vy) / len2, 0, 1) : 0;
            float ex = wx - t * vx, ey = wy - t * vy;
            float d = sqrtf(ex * ex + ey * ey) - width / 2;
            cover(px, py, c, alpha, clampf(0.5f - d, 0, 1));
        }
}

/* A small solid triangle: pointing 0 left, 1 right, 2 up, 3 down. */
void gfx_triangle_mark(float cx, float cy, float size, int pointing, color c)
{
    int px, py, sx, sy;

    for (py = (int)(cy - size - 1); py <= (int)(cy + size + 1); py++)
        for (px = (int)(cx - size - 1); px <= (int)(cx + size + 1); px++) {
            int in = 0;
            for (sy = 0; sy < 3; sy++)
                for (sx = 0; sx < 3; sx++) {
                    float u = px + (sx + 0.5f) / 3 - cx, v = py + (sy + 0.5f) / 3 - cy, a, b;
                    switch (pointing) {
                    case 0: a = -u; b = v; break;
                    case 1: a = u; b = v; break;
                    case 2: a = -v; b = u; break;
                    default: a = v; b = u; break;
                    }
                    /* a along the point, b across: a <= size/2, |b| <= (size/2 - a) */
                    if (a >= -size / 2 && a <= size / 2 && fabsf(b) <= (size / 2 - a) * 0.9f)
                        in++;
                }
            cover(px, py, c, 256, in / 9.0f);
        }
}

/* ---- text ----------------------------------------------------------------------------------- */

static int icon_size(const font_face *f)
{
    return f->ascent * 9 / 10 + 2;
}

/* One of the PSP's button symbols on a round chip; returns its width with the gap after it. */
static int draw_icon(const font_face *f, int x, int y, int which, color c)
{
    float d = (float)icon_size(f), r = d / 2, cx = x + r, cy = y - f->ascent * 0.36f, s = r * 0.48f;

    gfx_circle(cx, cy, r, C_INK4, 256);
    gfx_ring(cx, cy, r - 0.5f, 1, C_WHITE, 30);
    switch (which) {
    case 1:     /* cross */
        gfx_line(cx - s, cy - s, cx + s, cy + s, 1.6f, c, 256);
        gfx_line(cx - s, cy + s, cx + s, cy - s, 1.6f, c, 256);
        break;
    case 2:     /* circle */
        gfx_ring(cx, cy, s, 1.6f, c, 256);
        break;
    case 3:     /* triangle */
        gfx_line(cx, cy - s, cx + s, cy + s * 0.75f, 1.5f, c, 256);
        gfx_line(cx + s, cy + s * 0.75f, cx - s, cy + s * 0.75f, 1.5f, c, 256);
        gfx_line(cx - s, cy + s * 0.75f, cx, cy - s, 1.5f, c, 256);
        break;
    default:    /* square */
        gfx_line(cx - s, cy - s, cx + s, cy - s, 1.5f, c, 256);
        gfx_line(cx + s, cy - s, cx + s, cy + s, 1.5f, c, 256);
        gfx_line(cx + s, cy + s, cx - s, cy + s, 1.5f, c, 256);
        gfx_line(cx - s, cy + s, cx - s, cy - s, 1.5f, c, 256);
        break;
    }
    return (int)d + 3;
}

static const font_glyph *glyph(const font_face *f, unsigned char ch)
{
    int i = ch - f->first;

    if (i < 0 || i >= f->count)
        i = '?' - f->first;
    return &f->glyphs[i];
}

static int width_n(const font_face *f, const char *s, int n)
{
    int x8 = 0, i;

    for (i = 0; i < n && s[i]; i++) {
        unsigned char ch = (unsigned char)s[i];
        if (ch >= 1 && ch <= 4)
            x8 += (icon_size(f) + 3) * 8;
        else
            x8 += glyph(f, ch)->advance;
    }
    return (x8 + 7) / 8;
}

int gfx_text_width(const font_face *f, const char *s)
{
    return width_n(f, s, 1 << 30);
}

static int text_n(const font_face *f, int x, int y, const char *s, int n, color c)
{
    int x8 = x * 8, i;

    for (i = 0; i < n && s[i]; i++) {
        unsigned char ch = (unsigned char)s[i];
        const font_glyph *g;
        int gx, gy, px, py;

        if (ch >= 1 && ch <= 4) {
            x8 += draw_icon(f, x8 / 8, y, ch, c) * 8;
            continue;
        }
        g = glyph(f, ch);
        gx = x8 / 8 + g->left;
        gy = y + g->top;
        for (py = 0; py < g->h; py++) {
            const unsigned char *bits = f->bits + g->offset + py * g->w;
            for (px = 0; px < g->w; px++)
                if (bits[px])
                    gfx_blend(gx + px, gy + py, c, bits[px] + (bits[px] >> 7));
        }
        x8 += g->advance;
    }
    return (x8 + 7) / 8 - x;
}

int gfx_text(const font_face *f, int x, int y, const char *s, color c)
{
    return text_n(f, x, y, s, 1 << 30, c);
}

int gfx_text_right(const font_face *f, int x, int y, const char *s, color c)
{
    int w = gfx_text_width(f, s);

    gfx_text(f, x - w, y, s, c);
    return w;
}

int gfx_text_center(const font_face *f, int x, int y, const char *s, color c)
{
    int w = gfx_text_width(f, s);

    gfx_text(f, x - w / 2, y, s, c);
    return w;
}

int gfx_text_wrap(const font_face *f, int x, int y, int w, int line_h, const char *s, color c)
{
    int lines = 0;

    while (*s) {
        int fit = 0, i = 0;

        /* The longest run of whole words that fits; a word longer than a line is cut. */
        while (s[i] && s[i] != '\n') {
            int end = i;
            while (s[end] && s[end] != ' ' && s[end] != '\n')
                end++;
            if (width_n(f, s, end) > w && fit > 0)
                break;
            fit = end;
            i = end;
            while (s[i] == ' ')
                i++;
            if (width_n(f, s, fit) > w)
                break;
        }
        if (fit == 0)
            fit = i > 0 ? i : 1;
        text_n(f, x, y + lines * line_h, s, fit, c);
        lines++;
        s += fit;
        while (*s == ' ')
            s++;
        if (*s == '\n')
            s++;
    }
    return lines;
}
