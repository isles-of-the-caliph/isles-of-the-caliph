#ifndef ISLES_NATIVE_PROFILE_H
#define ISLES_NATIVE_PROFILE_H
#include "mod_rules.h"
/* Sidecars are bound to the exact native Save.txt contents. */
int isles_profile_load(char *base,int slot,IslesProfile *profile);
int isles_profile_save(char *base,int slot,IslesProfile *profile,int rebind);
#endif
