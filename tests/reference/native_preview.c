/* Rendering/input pilot. Not a release runtime: no persistence or world
 * mutations. This validates the extension architecture before save hooks. */
#include "mod_menu.h"
#include "symbols.h"
#define V(o) (*(int *)(base+(o)))
#define PTR(o) (*(int **)(base+(o)))
#define API(o,ret,args) ((ret (__attribute__((stdcall)) *)args)V(o))
typedef struct {int x,y,z;} NativeVec;
static IslesProfile profile;
static IslesMenu menu;
static int initialized,previous,prior_menu,preview_frames;
static int down(char *base,int offset){int *p=PTR(offset);return p && *p;}
static int panel_shown(char *base,int offset){char *p=(char *)PTR(offset);return p && (*(int *)(p+28)&16384);}
static void paint_text(void *ctx,int x,int y,const char *text,int selected,int disabled){
    char *base=ctx;int *size=PTR(S_screen_size);
    NativeVec color={disabled?100*1024:220*1024,disabled?100*1024:220*1024,selected?255*1024:(disabled?100:220)*1024};
    ((void (*)(const char *,int,int,NativeVec *))V(0x26b30))(text,x*size[0]/640,y*size[1]/360,&color);
}
static void paint_background(void *ctx,int x,int y,int w,int h){
    char *base=ctx;int *size=PTR(S_screen_size);
    NativeVec pos={x*size[0]/640,y*size[1]/360,0},extent={w*size[0]/640,h*size[1]/360,0};
    NativeVec color={18*1024,24*1024,32*1024};
    ((void (*)(void *,NativeVec *,void *,NativeVec *,void *,NativeVec *,int,int))V(0x26b2c))
        (0,&pos,0,&extent,0,&color,100*1024,0);
}
void isles_native_frame(char *base,char *frame){
    (void)frame;++preview_frames;
    if(!initialized){isles_defaults(&profile,1,1);initialized=1;}
    int focused=down(base,S_window_focus);
    int buttons=(down(base,0x27d68)?1:0)|(down(base,S_key_esc)?2:0)
        |(down(base,S_key_cuu)?4:0)|(down(base,S_key_cud)?8:0)
        |(down(base,S_key_cul)?16:0)|(down(base,S_key_cur)?32:0)
        |(down(base,0x27d38)?64:0); /* key_enter verified in build */
    int pressed=focused?buttons&~previous:0;previous=buttons;
    if(pressed&1){
        if(menu.open){menu.open=0;V(S_menu_on)=prior_menu;}
        else if(!V(S_level_loading) && V(S_game_start) && V(S_player_health)>0
                && !V(S_inv_on) && !V(S_map_on) && !panel_shown(base,S_dialogue_pan)){
            prior_menu=V(S_menu_on);isles_menu_open(&menu,&profile);V(S_menu_on)=10*1024;
        }
    }
    if(menu.open){
        if(pressed&2){menu.open=0;V(S_menu_on)=prior_menu;}
        if(pressed&4)menu.row=(menu.row+11)%12;
        if(pressed&8)menu.row=(menu.row+1)%12;
        /* Pilot navigation only: do not change game resources or settings. */
        if(menu.row==8 && (pressed&(16|32|64)))menu.page=(menu.page+((pressed&16)?3:1))%4;
        if(menu.row==11 && (pressed&64)){menu.open=0;V(S_menu_on)=prior_menu;}
        if(menu.open){
            V(S_menu_on)=10*1024;
            IslesPainter painter={base,paint_text,paint_background};
            isles_menu_render(&menu,&profile,painter);
            paint_text(base,100,310,"F6 / Escape closes - navigation preview",0,0);
        }
    }
    V(0x1966c0-0x45+16)=menu.open;
}
