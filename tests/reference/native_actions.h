#ifndef ISLES_NATIVE_ACTIONS_H
#define ISLES_NATIVE_ACTIONS_H
#include "mod_rules.h"
/* 0 unchanged, 1 cleansed, 2 repaired cached state only (no penalty). */
int isles_cleanse_native(IslesProfile *p,char *base);
int isles_boost_native(IslesProfile *p,int *value,int maximum,enum IslesBoost kind,int alive);
int isles_clock_minutes(int height,int direction);
int isles_clock_phase_minutes(int minutes,int *height,int *direction);
int isles_clock_phase(int hour,int *height,int *direction);
#endif
