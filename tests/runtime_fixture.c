#include "runtime.h"
static IslesProfile fixture={.schema=ISLES_SCHEMA,.profile_id_lo=1,.settings={127,180,32000,0,80,0,1}};
IslesProfile *isles_profile(void){return &fixture;}
int isles_menu_visible(void){return 0;}
int isles_feature(unsigned feature){return !!(fixture.settings.features&feature);}
int isles_runtime_ready(void){return 1;}
