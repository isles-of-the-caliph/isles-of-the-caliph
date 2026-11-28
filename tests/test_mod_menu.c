#include <assert.h>
#include <string.h>
#include "mod_menu.h"
static int draws,hud_check,offset_seen,flora_on,flora_off;
static void text(void *c,int x,int y,const char *s,int sel,int dis){(void)c;(void)x;(void)y;(void)sel;(void)dis;assert(strlen(s)<96);if(hud_check){assert(x==580 && y==253 && strlen(s)==5 && s[2]==':');}if(strstr(s,"(+23)"))offset_seen=1;if(strstr(s,"Flora Faces Player: On"))flora_on++;if(strstr(s,"Flora Faces Player: Off"))flora_off++;draws++;}
static void bg(void *c,int x,int y,int w,int h){(void)c;(void)x;(void)y;(void)w;(void)h;}
int main(void){
    IslesProfile p;IslesMenu m={0};IslesResources r={99,100,99,100,0};
    IslesPainter paint={0,text,bg,0};isles_defaults(&p,1,2);
    isles_menu_open(&m,&p);m.row=3;isles_menu_activate(&m,&p,&r,1);
    assert(p.settings.invert_y);
    isles_menu_cancel(&m);isles_menu_open(&m,&p);assert(p.settings.invert_y);
    m.row=2;assert(isles_menu_slider(&m,&p,0) && p.settings.sensitivity_milli==1);
    assert(isles_menu_slider(&m,&p,900) && p.settings.sensitivity_milli==2000);
    m.row=4;assert(isles_menu_slider(&m,&p,335) && p.settings.pitch_limit==0);
    assert(isles_menu_slider(&m,&p,425) && p.settings.pitch_limit==40);
    assert(isles_menu_slider(&m,&p,515) && p.settings.pitch_limit==80);
    m.row=5;assert(isles_menu_slider(&m,&p,900) && p.settings.speed_milli==128000);
    m.row=9;assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_SAVE_SETTINGS);
    assert(!p.settings.invert_y && p.settings.sensitivity_milli==180 && p.settings.speed_milli==32000);
    m.page=ISLES_WORLD;m.row=0;isles_menu_activate(&m,&p,&r,1);assert(m.binding==1);
    assert(p.settings.features&ISLES_FLIGHT);m.binding=0;
    draws=0;isles_hud_render(&p,paint);assert(!draws);
    m.page=ISLES_ASSISTANCE;m.row=0;isles_menu_activate(&m,&p,&r,1);assert(r.health==100);
    hud_check=1;isles_hud_render(&p,paint);hud_check=0;assert(draws==1);
    m.row=3;assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_CLEANSE);
    m.row=4;isles_menu_activate(&m,&p,&r,1);assert(!p.god_mode);
    isles_complete(&p);isles_menu_activate(&m,&p,&r,1);assert(p.god_mode);
    draws=0;isles_hud_render(&p,paint);assert(!draws);
    m.page=ISLES_ENEMIES;m.row=1;assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_NONE);
    isles_defeat(&p,0,1);assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_SPAWN);
    m.page=ISLES_WORLD;m.row=3;m.clock_hour=23;isles_menu_activate(&m,&p,&r,1);assert(m.clock_hour==0);
    m.row=4;IslesRequest q=isles_menu_activate(&m,&p,&r,1);assert(q.kind==ISLES_SET_TIME && q.value==0);
    m.row=3;m.clock_hour=m.clock_base_hour=0;m.clock_minute=37;
    isles_menu_activate(&m,&p,&r,-1);assert(m.clock_hour==23 && m.clock_adjusted);
    isles_menu_render(&m,&p,paint);assert(offset_seen);
    m.row=4;assert(isles_menu_activate(&m,&p,&r,1).value==23*60+37);
    for(int page=0;page<4;page++){m.page=page;isles_menu_render(&m,&p,paint);}
    m.page=ISLES_WORLD;m.row=4;isles_menu_move(&m,1);
#ifdef ISLES_RUST_FIXTURE
    assert(m.row==5 && isles_menu_hit(&m,83,ISLES_ROW_Y+5*18)==5);
    assert(!(p.settings.features&128));flora_on=flora_off=0;isles_menu_render(&m,&p,paint);assert(flora_on==1 && !flora_off);
    assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_SAVE_SETTINGS && (p.settings.features&128));
    isles_menu_render(&m,&p,paint);assert(flora_off==1);
    assert(isles_menu_activate(&m,&p,&r,-1).kind==ISLES_SAVE_SETTINGS && !(p.settings.features&128));
    isles_menu_move(&m,1);assert(m.row==8);isles_menu_move(&m,-1);assert(m.row==5);
#else
    assert(m.row==8);
#endif
    isles_menu_move(&m,-1);assert(m.row==4);
    m.page=ISLES_ASSISTANCE;m.row=4;isles_menu_move(&m,1);assert(m.row==8);
    m.page=ISLES_ENEMIES;m.row=1;isles_menu_move(&m,1);assert(m.row==8);
    assert(!isles_menu_selectable(&m,2) && !isles_menu_selectable(&m,7));
    m.page=ISLES_ENEMIES;m.row=1;m.enemy_type=3;
    isles_menu_cancel(&m);isles_menu_open(&m,&p);
    assert(m.page==ISLES_ENEMIES && m.row==1 && m.enemy_type==3);
    m.page=ISLES_CONTROLS;m.row=0;
    isles_menu_activate(&m,&p,&r,1);
    assert(!(p.settings.features&(ISLES_FREE_MOVEMENT|ISLES_MOUSE_LOOK)));
    isles_menu_move(&m,-1);assert(m.row==7);
    isles_menu_move(&m,-1);assert(m.row==6);
    isles_menu_move(&m,1);assert(m.row==7);
    for(int row=1;row<=5;row++)assert(!isles_menu_selectable(&m,row));
    assert(isles_menu_hit(&m,83,ISLES_ROW_Y+29)==7);
    assert(isles_menu_hit(&m,335,ISLES_ROW_Y+15)==-1);
    m.row=2;int sensitivity=p.settings.sensitivity_milli;
    assert(!isles_menu_slider(&m,&p,900));
    isles_menu_activate(&m,&p,&r,1);assert(p.settings.sensitivity_milli==sensitivity);
    draws=0;isles_menu_render(&m,&p,paint);assert(draws==8); /* Includes version footer. */
    m.row=0;isles_menu_activate(&m,&p,&r,1);
    assert((p.settings.features&3)==3);
    isles_menu_move(&m,1);assert(m.row==2);
    m.row=10;assert(isles_menu_activate(&m,&p,&r,1).kind==ISLES_CLOSE);assert(!m.open);
    return 0;
}
