/* Native integration. All engine values are signed 22.10 fixed point. */
#include "mod_menu.h"
#include "runtime.h"
#include "native_profile.h"
#include "native_actions.h"
#include "native_options.h"
#include "enemy_catalog.h"
#include "symbols.h"
#include "shortcuts.h"
#include "repeat.h"
typedef unsigned int U;
#define V(o) (*(int *)(base+(o)))
#define PTR(o) (*(int **)(base+(o)))
#define API(o,ret,args) ((ret (__attribute__((stdcall)) *)args)V(o))
#define SHARED(o) V(0x1966c0-0x45+(o))
typedef struct {int x,y,z;} NativeVec;
static IslesProfile profile;
static IslesMenu menu;
static int initialized,previous,prior_menu,guard,slot,was_active,dirty,persist_error;
static U last_tick,last_persist;
static IslesRepeat boost_repeat;
static int loading_profile;
static const char *notice;
static int mx,my,mouse_initialized,slider_drag;
static unsigned char shortcut_held[ISLES_SHORTCUT_COUNT];
static int down(char *base,int offset){int *p=PTR(offset);return p && *p;}
static int panel_shown(char *base,int offset){char *p=(char *)PTR(offset);return p && (*(int *)(p+28)&16384);}
IslesProfile *isles_profile(void){return &profile;}
int isles_menu_visible(void){return menu.open || guard;}
int isles_feature(unsigned f){return !!(profile.settings.features&f);}
int isles_runtime_ready(void){return initialized;}
void controller(char *base,char *frame);
/* Reuse the owner's native textures at runtime; never redistribute them. */
static void *ui_frame,*ui_button,*ui_menu;
static int ui_menu_attempted,ui_font_height,ui_menu_width,ui_menu_height;
static void texture(char *base,void *map,int x,int y,int w,int h,int sx,int sy,int sw,int sh){
    if(!map)return;
    int *screen=PTR(S_screen_size);
    NativeVec pos={x*screen[0]/640,y*screen[1]/360,0};
    NativeVec origin={sx*1024,sy*1024,0},size={sw*1024,sh*1024,0};
    NativeVec scale={w*screen[0]/(640*sw),h*screen[1]/(360*sh),0};
    NativeVec color={255*1024,255*1024,255*1024};
    ((void (*)(void *,NativeVec *,NativeVec *,NativeVec *,NativeVec *,NativeVec *,int,int))V(0x26b2c))
        (map,&pos,&origin,&size,&scale,&color,100*1024,0);
}
static void solid(char *base,int x,int y,int w,int h,int blue,int green,int red){
    int *size=PTR(S_screen_size);
    NativeVec pos={x*size[0]/640,y*size[1]/360,0},extent={w*size[0]/640,h*size[1]/360,0};
    NativeVec color={blue*1024,green*1024,red*1024};
    ((void (*)(void *,NativeVec *,void *,NativeVec *,void *,NativeVec *,int,int))V(0x26b2c))
        (0,&pos,0,&extent,0,&color,100*1024,0);
}
static void paint_text(void *ctx,int x,int y,const char *text,int selected,int disabled){
    char *base=ctx;int *size=PTR(S_screen_size);
    /* Native draw_textmode: normal weight, point height, opaque.
     * Cache by resolution: rebuilding a TrueType font each frame is costly. */
    int font_height=15*size[1]/360;
    if(V(0x26b34) && font_height!=ui_font_height){
        ((void (*)(const char *,int,int,int))V(0x26b34))("Arial",0,font_height,100*1024);
        ui_font_height=font_height;
    }
    int selection_width=menu.row==10?60:menu.row>=8?190:menu.page==ISLES_CONTROLS?232:470;
    if(selected){
        if(!ui_button && V(0x26694))ui_button=((void *(*)(const char *))V(0x26694))("button_menu2.png");
        if(ui_button)texture(base,ui_button,x-4,y-1,selection_width,ISLES_ROW_STEP,0,0,332,22);
        else solid(base,x-4,y-1,selection_width,ISLES_ROW_STEP,25,170,230);
    }
    int hud=(x==580 && y==253);
    if(hud && menu.open){x-=70;y+=ISLES_MENU_Y-120;}
    int parchment=ui_menu && menu.open && !hud;
    int shade=disabled?(parchment?100:140):selected?25:parchment?35:230;
    NativeVec color={shade*1024,shade*1024,shade*1024};
    ((void (*)(const char *,int,int,NativeVec *))V(0x26b30))(text,x*size[0]/640,y*size[1]/360,&color);
}
static void paint_background(void *ctx,int x,int y,int w,int h){
    char *base=ctx;
    if(w==ISLES_MENU_W && h==ISLES_MENU_H){
        if(!ui_menu_attempted && V(0x26694)){
            ui_menu_attempted=1;
            ui_menu=((void *(*)(const char *))V(0x26694))("isles-menu.png");
            if(ui_menu && V(0x26708) && V(0x266b8)){
                ui_menu_width=((int (*)(void *))V(0x26708))(ui_menu)/1024;
                ui_menu_height=((int (*)(void *))V(0x266b8))(ui_menu)/1024;
            }
            if(ui_menu_width<=0 || ui_menu_height<=0)ui_menu=0;
        }
        if(ui_menu){texture(base,ui_menu,x,y,w,h,0,0,ui_menu_width,ui_menu_height);return;}
    }
    if(w==80 && h==34 && menu.open){x-=70;y+=ISLES_MENU_Y-120;}
    if(!ui_frame && V(0x26694))ui_frame=((void *(*)(const char *))V(0x26694))("dialogue.png");
    if(!ui_frame){solid(base,x,y,w,h,35,90,130);solid(base,x+3,y+3,w-6,h-6,15,25,35);}
    else {
        /* Nine slices preserve native border thickness at every panel size. */
        int dx[4]={x,x+9,x+w-9,x+w},dy[4]={y,y+9,y+h-9,y+h};
        int sx[4]={0,9,199,208},sy[4]={0,9,127,136};
        for(int j=0;j<3;j++)for(int i=0;i<3;i++)
            texture(base,ui_frame,dx[i],dy[j],dx[i+1]-dx[i],dy[j+1]-dy[j],sx[i],sy[j],sx[i+1]-sx[i],sy[j+1]-sy[j]);
    }
    if(w==80 && h==34)solid(base,x+9,y+9,w-18,h-18,0,0,0);
}

static void slider_box(char *base,int x,int y,int w,int h,int bright){
    int *size=PTR(S_screen_size);
    NativeVec pos={x*size[0]/640,y*size[1]/360,0},extent={w*size[0]/640,h*size[1]/360,0};
    NativeVec color={bright?50*1024:20*1024,bright?180*1024:40*1024,bright?230*1024:60*1024};
    ((void (*)(void *,NativeVec *,void *,NativeVec *,void *,NativeVec *,int,int))V(0x26b2c))
        (0,&pos,0,&extent,0,&color,100*1024,0);
}
static void paint_slider(void *ctx,int x,int y,int width,int value,int min,int max,int selected){
    char *base=ctx;int at=(value-min)*(width-6)/(max-min);
    slider_box(base,x,y+5,width,2,0);slider_box(base,x,y+5,at+3,2,1);
    (void)selected;solid(base,x+at-1,y,8,12,0,0,0);
    slider_box(base,x+at,y+1,6,10,1);
}

static int world_safe(char *base){
    return V(S_game_start) && V(S_player_health)>0 && !V(S_level_loading)
        && !V(S_inv_on) && !V(S_map_on) && !panel_shown(base,S_dialogue_pan)
        && !panel_shown(base,S_quest_pan) && !panel_shown(base,S_intro_pan)
        && !panel_shown(base,S_config_pan)
        && !panel_shown(base,0x2688c) && !panel_shown(base,0x26890);
}
static void persist(char *base,int rebind){
    if(slot && dirty){persist_error=!isles_profile_save(base,slot,&profile,rebind);if(!persist_error)dirty=0;}
}
static void close_menu(char *base){menu.open=0;menu.binding=0;slider_drag=0;V(S_menu_on)=prior_menu;guard=1;persist(base,0);}
static void open_menu(char *base){
    prior_menu=V(S_menu_on);isles_menu_open(&menu,&profile);V(S_menu_on)=10*1024;
    guard=1;mouse_initialized=0;notice=0;
}
void isles_native_event(char *base,char *frame,int event){
    if(event==8){isles_options_apply(base);mouse_initialized=0;slider_drag=0;return;}
    if(event==9){isles_options_labels(base);return;}
    if(event==7){
        char *enemy=PTR(S_my)?*(char **)PTR(S_my):0;
        if(initialized && enemy && *(int *)(enemy+148+99*4)<=0){
            int index=isles_enemy_index(*(int *)(enemy+148)/1024,*(int *)(enemy+152)/1024);
            /* This hook is exclusively the native player XP-award death path. */
            if(index>=0 && !isles_can_spawn(&profile,index)){isles_defeat(&profile,index,1);dirty=1;persist(base,0);}
        }
        return;
    }
    if(event==6){
        /* Read the sidecar before native loading can trigger an autosave. */
        int target=*(int *)frame/1024;
        isles_defaults(&profile,1,1);slot=0;
        if(isles_profile_load(base,target,&profile))slot=target;
        initialized=1;dirty=0;persist_error=0;
        loading_profile=1;SHARED(44)=0;menu.open=0;was_active=0;return;
    }
    if(event==4){
        int stage=*(int *)frame/1024;
        /* These are the four ending scenes; stage 3 is only the accountability table. */
        if(initialized && (stage==1 || stage==2 || stage==4 || stage==5)){
            isles_complete(&profile);dirty=1;persist(base,0);
        }
        return;
    }
    if(event==2){
        loading_profile=0;SHARED(44)=0;
        isles_defaults(&profile,API(0x25c80,U,(void))()|1u,0x49534c32);
        slot=0;initialized=1;dirty=1;persist_error=0;menu.open=0;was_active=0;
    }else if(event==1){
        int target=*(int *)frame/1024;SHARED(44)=0;
        if(!loading_profile){
            isles_defaults(&profile,1,1);slot=0;
            if(isles_profile_load(base,target,&profile))slot=target;
        }
        loading_profile=0;
        initialized=1;dirty=0;persist_error=0;menu.open=0;was_active=0;
    }else if(event==3){
        if(!initialized){isles_defaults(&profile,1,1);initialized=1;}
        if(*(int *)(frame+8)<=0){persist_error=1;return;}
        slot=*(int *)frame/1024;dirty=1;persist(base,1);
    }
}
int isles_native_init(char *base,unsigned char *module,U size){
    U *h=(U *)module;
    /* The installer extracts this function from the user's verified game.
     * Internal relative branches stay valid; only external calls and the
     * compiler's self-location subtraction need rebasing. */
    U off=h[7],length=h[8],table=h[9],count=h[10];
    if(off<64 || off>size || length!=0x2504 || length>size-off
       || table>size || count>64 || count*8>size-table)return 0;
    unsigned char *native=module+off;
    if(native[0]!=0x55 || native[4]!=0xe8 || native[12]!=0x81 || native[13]!=0xeb)return 0;
    *(U *)(native+14)=(U)(native+9)-(U)base;
    U *rel=(U *)(module+table);
    for(U i=0;i<count;i++){
        U at=rel[2*i],target=rel[2*i+1];
        if(at>length-5 || native[at]!=0xe8 || target<0x3ab9d || target>=0x280000)return 0;
        *(U *)(native+at+1)=(U)(base+target-0x45)-(U)(native+at+5);
    }
    SHARED(28)=(int)native;
    isles_defaults(&profile,1,1);
    return 1;
}
static int mouse_position(char *base,int *x,int *y){
    int *h=PTR(S_hWnd);int rect[4],point[2];
    if(!h || !*h || !API(S_GetClientRect,int,(int,void *))(*h,rect)
       || !API(S_GetCursorPos,int,(void *))(point)
       || !API(S_ScreenToClient,int,(int,void *))(*h,point) || rect[2]<=0 || rect[3]<=0)return 0;
    *x=point[0]*640/rect[2];*y=point[1]*360/rect[3];return 1;
}
static void activate(char *base,int direction){
    if(!world_safe(base))return;
    if(menu.page==ISLES_CONTROLS && menu.row==0 && V(0x196690-0x45+12)
       && (profile.settings.features&ISLES_FREE_MOVEMENT)){
        notice="Land Before Disabling Free Movement";return;
    }
    notice=0;
    if(menu.page==ISLES_ASSISTANCE && menu.row>=0 && menu.row<3){
        int offsets[3]={S_player_health,S_player_stamina,0x28698};
        int maximum=menu.row==0?100*1024:V(0x27ff0);
        if(isles_boost_native(&profile,(int *)(base+offsets[menu.row]),maximum,
                             (enum IslesBoost)menu.row,V(S_player_health)>0)){
            notice="Movement Speed Penalty: +1 Minute";dirty=1;persist(base,0);
        }else if(profile.god_mode)notice="Boosts Are Unavailable In God Mode";
        else notice=menu.row==0?"HP Is Full - No Boost Used":menu.row==1?"Stamina Is Full - No Boost Used":"Silver Is At Its Limit";
        return;
    }
    if(menu.page==ISLES_ASSISTANCE && menu.row==3){
        int cleansed=isles_cleanse_native(&profile,base);
        if(cleansed==2)notice="Ailment Indicators Refreshed - No Penalty";
        else if(cleansed){
            notice=profile.god_mode?"Ailments Cleansed - Energy Restored":"Ailments Cleansed - Penalty: +1 Minute";
            dirty=1;persist(base,0);
        }else notice="No Ailments - Energy Already Full";
        return;
    }
    if(menu.page==ISLES_ASSISTANCE && menu.row==4){
        if(isles_set_god(&profile,!profile.god_mode)){dirty=1;persist(base,0);}
        return;
    }
    IslesResources unused={0};
    IslesRequest request=isles_menu_activate(&menu,&profile,&unused,direction);
    if(request.kind==ISLES_CLOSE){close_menu(base);return;}
    if(request.kind==ISLES_SAVE_SETTINGS){dirty=1;persist(base,0);}
    if(request.kind==ISLES_SPAWN){
        if(isles_can_spawn(&profile,request.value)){
            isles_spawn_native(base,request.value);notice=isles_spawn_message();
        }
    }
    if(request.kind==ISLES_SET_TIME){
        int height,dir;char *sun=(char *)PTR(0x26cc8);
        if(sun && isles_clock_phase_minutes(request.value,&height,&dir)){
            *(int *)(sun+24)=height;*(int *)(sun+152)=dir;
            V(0x2a498)=height;V(0x2a484)=dir;V(S_checking_light)=1024;
            menu.clock_adjusted=0;menu.clock_base_hour=menu.clock_hour;
        }
    }
}
void isles_native_frame(char *base,char *frame){
    isles_options_audio(base);
    U now=API(0x25c80,U,(void))();
    if(!initialized){
        int pending=SHARED(32),target=SHARED(36);
        /* A queued save has no retained native frame/file handle. Load its
         * finished file normally instead of reading past this local word. */
        if(pending)isles_native_event(base,(char *)&target,pending==3?1:pending);
        if(!initialized){
            int target=V(0x2901c);isles_native_event(base,(char *)&target,1);
        }
        last_tick=last_persist=now;
    }
    int focused=down(base,S_window_focus);
    int buttons=(down(base,0x27d68)?1:0)|(down(base,S_key_esc)?2:0)
        |(down(base,S_key_cuu)?4:0)|(down(base,S_key_cud)?8:0)
        |(down(base,S_key_cul)?16:0)|(down(base,S_key_cur)?32:0)
        |(down(base,0x27d38)?64:0)|(down(base,S_mouse_left)?128:0);
    int pressed=focused?buttons&~previous:0;previous=buttons;
    if(!(buttons&(1|2|64|128)))guard=0;
    IslesPainter painter={base,paint_text,paint_background,paint_slider};
    int x=0,y=0,mouse_ok=focused && isles_feature(ISLES_MENU_MOUSE) && mouse_position(base,&x,&y);
    if(!menu.open && V(S_menu_on)==4096){
        paint_text(base,100,230,V(S_game_start)?"Mod Settings [F6]":"Mod Settings: load a game first",mouse_ok && x>=100 && x<540 && y>=230 && y<250,!V(S_game_start));
        if(mouse_ok && (pressed&128) && x>=100 && x<540 && y>=230 && y<250 && world_safe(base))open_menu(base);
    }
    int shortcut_pressed=-1;
    for(int i=0;i<ISLES_SHORTCUT_COUNT;i++){
        int held=focused && down(base,isles_shortcuts[i].offset);
        if(held && !shortcut_held[i])shortcut_pressed=i;
        shortcut_held[i]=held;
    }
    if(pressed&1){if(menu.open)close_menu(base);else if(world_safe(base))open_menu(base);}
    if(menu.open){
        if(!menu.clock_adjusted){
            int minutes=isles_clock_minutes(V(0x2a498),V(0x2a484));
            menu.clock_hour=menu.clock_base_hour=minutes/60;menu.clock_minute=minutes%60;
        }
        if(!world_safe(base)){close_menu(base);}
        else if(menu.binding){
            if(pressed&2){menu.binding=0;notice=0;guard=1;}
            else if(shortcut_pressed>=0){
                int other=menu.binding==1?profile.settings.lighting_key:profile.settings.flight_key;
                if(shortcut_pressed==other)notice="Key Already Used By The Other Shortcut";
                else {
                    if(menu.binding==1)profile.settings.flight_key=shortcut_pressed;
                    else profile.settings.lighting_key=shortcut_pressed;
                    menu.binding=0;notice=0;dirty=1;persist(base,0);guard=1;
                }
            }
        }
        else if(pressed&2)close_menu(base);
        else {
            if(pressed&4)isles_menu_move(&menu,-1);
            if(pressed&8)isles_menu_move(&menu,1);
            int hit=isles_menu_hit(&menu,x,y);
            if(mouse_ok && !slider_drag && mouse_initialized && (x!=mx || y!=my || (pressed&128)) && hit>=0)menu.row=hit;
            if(!guard && (pressed&(16|32|64)))activate(base,(pressed&16)?-1:1);
            if(!guard && mouse_ok && (pressed&128) && hit>=0){
                int slider_x=isles_menu_row_x(&menu,menu.row)+5;
                if(menu.page==ISLES_CONTROLS && (menu.row==2 || menu.row==4 || menu.row==5)
                   && x>=slider_x && x<=slider_x+180 && y>=isles_menu_row_y(&menu,menu.row)+15)slider_drag=menu.row+1;
                else activate(base,1);
            }
            if(slider_drag){
                if(mouse_ok && (buttons&128)){menu.row=slider_drag-1;if(isles_menu_slider(&menu,&profile,x)){dirty=1;notice=0;}}
                else {slider_drag=0;persist(base,0);}
            }
            mx=x;my=y;mouse_initialized=mouse_ok;
        }
        if(menu.open){
            V(S_menu_on)=10*1024;isles_menu_render(&menu,&profile,painter);
            paint_text(base,82,ISLES_FOOTER_Y,notice?notice:(persist_error?"Could Not Save Settings - Retrying":
                (menu.binding?"Press A Shortcut Key - Escape Cancels":"Arrows / Enter / Mouse - F6 / Escape Closes")),0,persist_error);
        }
    }
    int repeat_ok=menu.open && focused && !guard && !menu.binding
        && menu.page==ISLES_ASSISTANCE && menu.row>=0 && menu.row<3
        && !profile.god_mode && world_safe(base);
    if(isles_repeat_poll(&boost_repeat,now,buttons&64,pressed&64,menu.row,repeat_ok))activate(base,1);
    IslesActivity activity={V(S_game_start),V(S_player_health)>0,focused,
        V(S_menu_on)||V(S_inv_on)||V(S_map_on)||panel_shown(base,S_quest_pan)||panel_shown(base,S_config_pan)||panel_shown(base,0x2688c)||panel_shown(base,0x26890),
        V(S_level_loading),panel_shown(base,S_dialogue_pan)||panel_shown(base,S_intro_pan)};
    U elapsed=now-last_tick;last_tick=now;
    int active=isles_active(activity);
    if(profile.god_mode && profile.completed)profile.penalty_ms=0;
    if(active && was_active && elapsed<=1000 && profile.penalty_ms){isles_tick(&profile,elapsed,activity);dirty=1;}
    was_active=active;
    if(dirty && now-last_persist>=5000){persist(base,0);last_persist=now;}
    SHARED(40)=isles_penalized(&profile);
    SHARED(44)=profile.god_mode && profile.completed && !loading_profile && !V(S_level_loading);
    SHARED(16)=menu.open;SHARED(20)=profile.settings.features;SHARED(24)=profile.settings.pitch_limit;
    V(0x38ec8)=isles_feature(ISLES_MINIMAP_BELOW)?-500:500;
    if(V(S_game_start))isles_hud_render(&profile,painter);
    if(frame){
        controller(base,frame);
        if(!V(0x196600-0x45+4))SHARED(20)&=~ISLES_FREE_MOVEMENT;
    }
}
