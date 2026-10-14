#ifndef ISLES_RUNTIME_H
#define ISLES_RUNTIME_H
#include "mod_rules.h"
IslesProfile *isles_profile(void);
int isles_menu_visible(void);
int isles_feature(unsigned feature);
int isles_runtime_ready(void);
#endif
