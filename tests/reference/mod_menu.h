#ifndef ISLES_MOD_MENU_H
#define ISLES_MOD_MENU_H
#include "mod_rules.h"
enum { ISLES_MENU_X=44, ISLES_MENU_Y=44, ISLES_MENU_W=552, ISLES_MENU_H=220,
       ISLES_ROW_Y=ISLES_MENU_Y+45, ISLES_ROW_STEP=18, ISLES_ROW_END=ISLES_MENU_Y+183, ISLES_FOOTER_Y=ISLES_MENU_Y+181 };
enum IslesCommand { ISLES_NONE,ISLES_SET_TIME,ISLES_SPAWN,ISLES_SAVE_SETTINGS,ISLES_CLOSE,ISLES_CLEANSE };
enum IslesPage { ISLES_CONTROLS,ISLES_WORLD,ISLES_ASSISTANCE,ISLES_ENEMIES };
typedef struct {
    int open,page,row,enemy_type,clock_hour,previous_buttons;
    int binding,clock_base_hour,clock_minute,clock_adjusted;
    int movement_enabled;
} IslesMenu;
typedef struct { enum IslesCommand kind; int value; } IslesRequest;
typedef struct {
    void *context;
    void (*text)(void *context,int x,int y,const char *text,int selected,int disabled);
    void (*background)(void *context,int x,int y,int width,int height);
    void (*slider)(void *context,int x,int y,int width,int value,int min,int max,int selected);
} IslesPainter;
void isles_menu_open(IslesMenu *m,const IslesProfile *p);
void isles_menu_cancel(IslesMenu *m);
/* Returns only an authorized request. The native adapter must also recheck
 * world/placement validity immediately before executing any spawn request. */
IslesRequest isles_menu_activate(IslesMenu *m,IslesProfile *p,IslesResources *r,int direction);
int isles_menu_row_x(const IslesMenu *m,int row);
int isles_menu_row_y(const IslesMenu *m,int row);
int isles_menu_hit(const IslesMenu *m,int x,int y);
int isles_menu_selectable(const IslesMenu *m,int row);
void isles_menu_move(IslesMenu *m,int direction);
int isles_menu_slider(IslesMenu *m,IslesProfile *p,int x);
void isles_menu_render(const IslesMenu *m,const IslesProfile *p,IslesPainter painter);
void isles_hud_render(const IslesProfile *p,IslesPainter painter);
#endif
