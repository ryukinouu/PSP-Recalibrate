/*
 * PSP-Recalibrate: the stick correction and the settings file, shared by the plugin, the
 * calibration app and the tests that run on a PC. Plain C with no library calls, so the same
 * file builds for the PSP's kernel, its user mode and the host.
 *
 * The correction, for one reading of the stick (x, y in 0..255):
 *   1. Measured from the stick's own rest point, not from 128.
 *   2. Each half of each axis is scaled by how far the stick reached that way when it was
 *      calibrated (times `reach`), so an edge it can reach is full deflection.
 *   3. A dead zone around the rest point: inside it the stick reads as centred. Its size
 *      depends on the direction (eight measured sizes, blended between them), so a stick that
 *      comes back a little short from one side gets more room on that side only. Outside it
 *      the distance is scaled again so the dead zone's edge is 0 and the stick's edge is still
 *      full: nothing is lost at either end. To leave the dead zone the stick has to go a little
 *      further than to come into it (hysteresis), so a stick resting at its edge does not
 *      flicker.
 *   4. Let-go detection, for a stick that stays well off after it is let go from one side (a
 *      worn stick let go from below can stay at three quarters down). The calibration learns
 *      where it stays (a "band" per side). When the stick comes back from past that band and
 *      lands in it within a few readings, as a stick let go does, it reads as centred, and goes
 *      on reading so while it only wiggles there. It reads normally again as soon as it leaves
 *      the band. A player easing into the band, or moving through it, is not affected.
 *   5. `strength` blends between the stick as it is (0) and the correction (100).
 * Smoothing (recal_apply) holds the last value while the stick moves by no more than a step or
 * a few (more for a stick that measured wigglier), which takes the flicker out of a stick held
 * still, and follows any larger move at once, so it adds no delay.
 */
#ifndef RECAL_CORE_H
#define RECAL_CORE_H

/* The settings file's format: 2 is written; 1 (version 0.1.0: one round dead zone) is read. */
#define RECAL_FORMAT 2

/* Fixed point: 1.0 is RECAL_ONE. */
#define RECAL_ONE 4096

/* The eight directions, clockwise on the screen from the right. */
#define RECAL_DIRS 8
enum { RECAL_RIGHT, RECAL_DOWN_RIGHT, RECAL_DOWN, RECAL_DOWN_LEFT, RECAL_LEFT, RECAL_UP_LEFT, RECAL_UP, RECAL_UP_RIGHT };

/* Limits of the values in the settings file. */
#define RECAL_CENTER_MIN 32
#define RECAL_CENTER_MAX 223
#define RECAL_SPAN_MIN 24       /* the stick must reach at least this far each way */
#define RECAL_DEADZONE_MAX 50
#define RECAL_ZONE_MAX 50
#define RECAL_JITTER_MAX 40
#define RECAL_REACH_MIN 50
#define RECAL_SMOOTHING_MAX 3

/* Defaults for what the file does not say. */
#define RECAL_DEFAULT_DEADZONE 10   /* format 1: the whole dead zone */
#define RECAL_DEFAULT_MARGIN 3      /* format 2: the dead zone beyond the measured rest area */
#define RECAL_DEFAULT_STRENGTH 100
#define RECAL_DEFAULT_REACH 95
#define RECAL_DEFAULT_SMOOTHING 1
#define RECAL_DEFAULT_RECENTER 1
#define RECAL_DEFAULT_RELEASE 1

/*
 * A let-go is the stick landing in a band at most this many readings after it was past it,
 * having come in from there by at least RECAL_RELEASE_DROP of its travel and by
 * RECAL_RELEASE_SPEED a reading (in RECAL_ONE: 12 % and 6 %). A spring does that in one or two
 * readings; a thumb easing the stick back does not.
 */
#define RECAL_RELEASE_READINGS 3
#define RECAL_RELEASE_DROP 492
#define RECAL_RELEASE_SPEED 246
/* A band is watched out to at most this far along its side (95 %): beyond it is always "past". */
#define RECAL_FAR_MAX 3891

/* Where the stick stays after it is let go from one side, as measured (0..255). */
typedef struct {
    int set;
    int lo_x, hi_x, lo_y, hi_y;
} recal_band;

typedef struct {
    int format;     /* 1 or 2: as read, and written back the same */
    /* As measured on the PSP (0..255). */
    int center_x, center_y;
    int min_x, max_x, min_y, max_y;
    /* Format 1: how far apart the places it came to rest were (raw units); for people only. */
    int rest_spread;
    /* Format 2: how much the stick wiggles at rest (raw units, half the spread); how far the
       rest area reaches each way, in percent of the stick's travel that way; and the bands. */
    int jitter;
    int zone[RECAL_DIRS];
    recal_band stuck[RECAL_DIRS];
    /* The tuning. */
    int deadzone;   /* format 1: the dead zone; format 2: added to the rest area. Percent, 0..50 */
    int strength;   /* percent, 0..100; 0 leaves the stick as it is */
    int reach;      /* percent of the measured range that is full deflection, 50..100 */
    int smoothing;  /* 0 off, 1 light, 2 medium, 3 strong */
    int recenter;   /* the in-game re-centre combination: 1 on, 0 off */
    int release;    /* the let-go detection: 1 on, 0 off */
    /* When it was measured, "YYYY-MM-DD HH:MM", or empty. */
    char date[17];
} recal_settings;

/* What reading a settings file gave. */
enum {
    RECAL_OK = 0,
    RECAL_MISSING = 1,  /* no file (the caller decides this; recal_parse never returns it) */
    RECAL_BAD = 2,      /* a value is missing, out of range, or does not fit the others */
};

/* Format 2 with the tuning at its defaults and no calibration (all measured values 0). */
void recal_defaults(recal_settings *s);

/*
 * Reads the text of a settings file (`len` bytes, need not end in 0). Returns RECAL_OK with
 * *out filled in, or RECAL_BAD (and *bad_line, if given, the 1-based line at fault, or 0 when
 * a required value is missing or the values do not fit together). Unknown keys are skipped, so
 * a later version can add some; a later format number is refused.
 */
int recal_parse(const char *text, int len, recal_settings *out, int *bad_line);

/* 1 if the values are all in range and fit together. */
int recal_valid(const recal_settings *s);

/*
 * Writes the settings as the text of a settings file into buf (size bytes, 0-terminated), in
 * the settings' own format. Returns its length, or -1 if buf is too small. The PC app writes
 * exactly the same text.
 */
int recal_format(const recal_settings *s, char *buf, int size);

/* The words for the directions in the settings file ("down_right") and for people ("down-right"). */
extern const char *const RECAL_DIR_KEYS[RECAL_DIRS];
extern const char *const RECAL_DIR_WORDS[RECAL_DIRS];

/*
 * One band, ready to watch: the band with a margin to land in, and a wider one to stay in,
 * both only as far out along the band's side as `far`. Further out than that along its side
 * (and roughly on that side) is past it.
 */
typedef struct {
    int lo_x, hi_x, lo_y, hi_y;
    int out_lo_x, out_hi_x, out_lo_y, out_hi_y;
    int far;        /* along the side, RECAL_ONE = the edge */
} recal_trap;

/* The correction, ready to run: built once from the settings. */
typedef struct {
    int active;                  /* 0: readings pass through unchanged */
    int cx, cy;
    int span_l, span_r, span_u, span_d;  /* reach * distance to the edge, in 1/16 raw units */
    int zone[RECAL_DIRS];        /* dead zone each way, RECAL_ONE = the edge */
    int hyst;                    /* how much further the stick goes to leave the dead zone */
    int strength;                /* 0..100 */
    int smoothing;
    int hold;                    /* smoothing: changes of up to this many steps are held */
    int traps;                   /* bit d: trap[d] is watched */
    recal_trap trap[RECAL_DIRS];
} recal_map;

/* The correction for these settings; with s NULL or not valid, one that changes nothing. */
void recal_prepare(recal_map *m, const recal_settings *s);

/*
 * One reading corrected, as it would be on its own: the dead zone as the stick comes into it,
 * and no let-go detection (that depends on the readings before). *dead (if given) is set to 1
 * when the reading is inside the dead zone.
 */
void recal_correct(const recal_map *m, int x, int y, int *ox, int *oy, int *dead);

/* What the correction remembers between readings. */
typedef struct {
    int have, x, y;         /* the smoothing's last value */
    int inside;             /* in the dead zone (for the hysteresis) */
    int timed;
    unsigned int time;      /* the last reading's time */
    /* The last few readings, newest first: how far out each was (RECAL_ONE = the edge) if it
       was past a band, else -1; the sides whose bands it was past (bits, 1 << RECAL_...); and
       the way it pointed. */
    int past_r[RECAL_RELEASE_READINGS];
    int past_sides[RECAL_RELEASE_READINGS];
    int past_dir[RECAL_RELEASE_READINGS];
    int back, back_n;       /* the side it just left the band of (-1: none), readings since */
    int stuck;              /* the side it was let go from and stays off after (-1: none) */
} recal_state;

void recal_reset(recal_state *st);

/*
 * One reading corrected and smoothed in place. `time` is the reading's time stamp: readings
 * with the same one are the same reading seen again, and only a new one moves the let-go
 * detection on. *dead (if given) is 1 when the reading came out as centred.
 */
void recal_apply(const recal_map *m, recal_state *st, unsigned char *x, unsigned char *y, unsigned int time, int *dead);

/* Where the reading is, as a part of the way to the edge (RECAL_ONE = the edge), measured as
   the correction measures it. */
int recal_radius(const recal_map *m, int x, int y);

/* The direction (RECAL_RIGHT ...) a reading is in, from the map's rest point. */
int recal_direction(const recal_map *m, int x, int y);

/* 1 if (x, y) is inside the band's margin to land in. */
int recal_in_band(const recal_trap *t, int x, int y);

/* The integer square root of v (floor). */
unsigned int recal_isqrt(unsigned int v);

#endif
