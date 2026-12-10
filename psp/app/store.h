/*
 * The settings file on the memory stick, and what the app can see of the plugin's
 * installation. The file is SEPLUGINS/recalibrate/settings.txt on the device the app was
 * started from (ms0:, or ef0: on a PSP Go). A scripted test run has a SEPLUGINS folder of its
 * own inside the app's folder, so a test never touches the real one.
 */
#ifndef RECAL_STORE_H
#define RECAL_STORE_H

#include "../common/recal_core.h"

/* How the plugin is installed, as far as the files show it. */
enum { PLUGIN_MISSING, PLUGIN_UNLISTED, PLUGIN_LISTED_OFF, PLUGIN_LISTED_ON };

/* argv0 is the app's EBOOT.PBP; app_dir its folder. */
void store_init(const char *argv0, const char *app_dir, int scripted);
/* Reads the settings: RECAL_OK (into *s), RECAL_MISSING or RECAL_BAD. */
int store_load(recal_settings *s);
/* Writes the settings (dated now), keeping the file it replaces as settings.bak. 0, or < 0. */
int store_save(recal_settings *s);
int store_plugin(void);
const char *store_path(void);

#endif
