#include "controller.c"
static char memory[0x196700];
static int focus=1024,left,right,hwnd=42,enabled,mode,map,arrow=123;
static Vec pos,spot;
static int cursor[2]={320,245},foreground=42,width=640,height=360;
static int clipped,releases,redraws,fail;
#define CHECK(e) do { if(!(e)) fail++; } while(0)
static int __attribute__((stdcall)) fg(void) {return foreground;}
static int __attribute__((stdcall)) rect(int w,void *p) {
    int *r=p;r[0]=r[1]=0;r[2]=width;r[3]=height;return 1;
}
static int __attribute__((stdcall)) origin(int w,void *p) {return 1;}
static int __attribute__((stdcall)) clip(void *p) {clipped=p!=0;if(!p)releases++;return 1;}
static int __attribute__((stdcall)) cursorpos(void *p) {int *r=p;r[0]=cursor[0];r[1]=cursor[1];return 1;}
static int os_cursor=77,display_count=2,show_calls;
static int __attribute__((stdcall)) showcursor(int visible) {show_calls++;return display_count+=visible?1:-1;}
static int __attribute__((stdcall)) setcursor(int shape) {int old=os_cursor;os_cursor=shape;return old;}
static void redraw(void) {redraws++;}
static void inventory(int a,int b,int c,int d,int e,int f) {redraws++;}
void _start(void) {
    char *base=memory;
    P(S_window_focus)=&focus;P(S_mouse_left)=&left;P(S_mouse_right)=&right;
    P(S_hWnd)=&hwnd;P(S_enable_mouse)=&enabled;P(S_mouse_mode)=&mode;
    P(S_mouse_map)=&map;V(S_mouse_arrow)=arrow;P(S_mouse_pos)=(int *)&pos;P(0x280cc)=(int *)&spot;
    V(S_GetForegroundWindow)=(int)fg;V(S_GetClientRect)=(int)rect;
    V(S_ClientToScreen)=(int)origin;V(S_ClipCursor)=(int)clip;V(S_GetCursorPos)=(int)cursorpos;
    V(0x261b0)=(int)setcursor;V(0x2639c)=(int)showcursor;
    V(S_menu_position)=(int)redraw;V(0x5d0)=(int)inventory;
    V(S_menu_on)=1024;V(S_game_start)=1024;
    State *s=(State *)(base+0x196600-0x45);
    CHECK(sizeof(*s)<=128);
    ui_mouse(base);CHECK(clipped && mode==2048 && map==arrow && V(S_menu_num)==4096);
    CHECK(pos.x==(320-15)*1024);
    left=1;ui_mouse(base);CHECK(s->click);
    ui_mouse(base);CHECK(!s->click);left=0;ui_mouse(base);
    V(S_menu_num)=1024;ui_mouse(base);CHECK(V(S_menu_num)==1024); /* preserve keyboard selection */
    cursor[0]=20;left=1;ui_mouse(base);CHECK(!s->click);left=0;ui_mouse(base);
    foreground=99;ui_mouse(base);CHECK(!clipped && releases==1 && !s->focused);
    left=1;foreground=42;ui_mouse(base);CHECK(clipped && !s->click);left=0;ui_mouse(base);
    s->enabled=0;ui_mouse(base);CHECK(!clipped);s->enabled=1;
    V(S_menu_on)=4096;cursor[0]=390;cursor[1]=127;ui_mouse(base);CHECK(V(S_menu_num)==8192);
    width=1280;height=720;cursor[0]=780;cursor[1]=254;ui_mouse(base);CHECK(V(S_menu_num)==8192);
    width=640;height=360;V(S_menu_on)=0;V(S_inv_on)=1024;
    cursor[0]=120;cursor[1]=120;ui_mouse(base);CHECK(V(S_selected_slot)==15*1024);
    CHECK(V(0x2907c)==113*1024 && V(0x29080)==113*1024);
    right=1;ui_mouse(base);CHECK(s->back);ui_mouse(base);CHECK(!s->back);
#ifdef ISLES_RUST_FIXTURE
    /* Inventory seams, stationary reopen/modal return and merchant grid. */
    right=0;cursor[0]=71;cursor[1]=71;ui_mouse(base);CHECK(V(S_selected_slot)==1024);
    cursor[0]=72;cursor[1]=72;ui_mouse(base);CHECK(V(S_selected_slot)==8*1024);
    int selected=V(S_selected_slot), oldredraw=redraws;
    ui_mouse(base);CHECK(redraws==oldredraw); /* keyboard can keep its selection */
    V(S_selected_slot)=1024;ui_mouse(base);CHECK(V(S_selected_slot)==1024);
    V(S_inv_on)=0;ui_mouse(base);V(S_inv_on)=1024;ui_mouse(base);CHECK(V(S_selected_slot)==selected);
    int dialogue[8]={0},input[8]={0},merchant[8]={0};
    V(0x26a74)=(int)dialogue;V(0x273d8)=(int)input;V(0x2804c)=(int)merchant;
    dialogue[7]=16384;cursor[0]=114;cursor[1]=114;oldredraw=redraws;
    left=1;ui_mouse(base);CHECK(redraws==oldredraw && !s->click);
    left=0;dialogue[7]=0;ui_mouse(base);CHECK(V(S_selected_slot)==15*1024);
    input[7]=16384;cursor[0]=155;ui_mouse(base);CHECK(V(S_selected_slot)==15*1024);
    input[7]=0;ui_mouse(base);CHECK(V(S_selected_slot)==16*1024);
    V(0x28044)=1024;merchant[7]=16384;cursor[0]=365;cursor[1]=32;
    ui_mouse(base);CHECK(V(S_selected_slot)==37*1024 && V(0x2907c)==364*1024);
    cursor[0]=609;cursor[1]=276;ui_mouse(base);CHECK(V(S_selected_slot)==72*1024);
    cursor[0]=610;left=1;ui_mouse(base);CHECK(!s->click);left=0;
    width=1280;height=720;cursor[0]=730;cursor[1]=64;ui_mouse(base);CHECK(V(S_selected_slot)==37*1024);
    foreground=99;ui_mouse(base);V(S_selected_slot)=1024;foreground=42;ui_mouse(base);CHECK(V(S_selected_slot)==37*1024);
    V(0x28044)=0;merchant[7]=0;V(0x26a74)=V(0x273d8)=V(0x2804c)=0;
    width=640;height=360;
    /* Drag the native local map target, never the player; consume once/frame. */
    extern void map_pan_frame(char *,char *);
    char frame[64]={0}; int target[8]={0};
    *(int **)(frame+0x2c)=target;
    V(S_inv_on)=0;V(S_map_on)=1024;right=0;left=0;
    cursor[0]=200;cursor[1]=100;ui_mouse(base);
    left=1;ui_mouse(base);map_pan_frame(base,frame);
    CHECK(target[4]==0 && target[5]==0 && !s->click);
    cursor[0]+=20;cursor[1]+=10;ui_mouse(base);map_pan_frame(base,frame);
    CHECK(target[4]==-32000 && target[5]==16000 && !s->click);
    CHECK(*(int *)(frame+0x20)==target[4] && *(int *)(frame+0x24)==target[5]);
    map_pan_frame(base,frame);CHECK(target[4]==-32000);
    left=0;cursor[0]+=20;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==-32000);
    /* Keyboard panning can change the target between drags. */
    target[4]=100000;left=1;ui_mouse(base);
    cursor[0]-=10;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==116000);
    /* Resize cancels until a fresh press; scaled deltas match windowed input. */
    width=1280;height=720;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==116000);
    cursor[0]=400;cursor[1]=200;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==116000);
    left=0;ui_mouse(base);left=1;ui_mouse(base);
    cursor[0]+=40;cursor[1]+=20;ui_mouse(base);map_pan_frame(base,frame);
    CHECK(target[4]==84000 && target[5]==32000);
    foreground=99;ui_mouse(base);foreground=42;cursor[0]+=40;ui_mouse(base);
    map_pan_frame(base,frame);CHECK(target[4]==84000);
    /* A held button cannot start dragging after reopening or crossing the border. */
    V(S_map_on)=0;ui_mouse(base);V(S_map_on)=1024;ui_mouse(base);
    cursor[0]+=40;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==84000);
    left=0;ui_mouse(base);left=1;ui_mouse(base);cursor[0]=10;ui_mouse(base);
    cursor[0]=500;ui_mouse(base);map_pan_frame(base,frame);CHECK(target[4]==84000);
    /* Discard motion when closing/loading before the frame callback. */
    left=0;ui_mouse(base);left=1;ui_mouse(base);cursor[0]+=20;ui_mouse(base);
    V(S_map_on)=0;map_pan_frame(base,frame);CHECK(target[4]==84000);
    V(S_map_on)=1024;left=0;ui_mouse(base);left=1;ui_mouse(base);cursor[0]+=20;ui_mouse(base);
    V(0x27eac)=1024;map_pan_frame(base,frame);CHECK(target[4]==84000);V(0x27eac)=0;
    /* Static atlas pages are not the local navigation target. */
    V(0x27f48)=1024;left=0;ui_mouse(base);left=1;ui_mouse(base);cursor[0]+=20;ui_mouse(base);
    map_pan_frame(base,frame);CHECK(target[4]==84000);
    V(0x27f48)=0;V(S_map_on)=0;V(S_inv_on)=1024;left=0;
    width=640;height=360;cursor[0]=120;cursor[1]=120;ui_mouse(base);
    CHECK(display_count==-1 && os_cursor==77);
    int calls=show_calls;
    setcursor(99);ui_mouse(base);CHECK(display_count==-1 && show_calls==calls);
    foreground=99;ui_mouse(base);CHECK(display_count==2);
    calls=show_calls;ui_mouse(base);CHECK(show_calls==calls);
    foreground=42;ui_mouse(base);CHECK(display_count==-1);
    s->enabled=0;cursor[0]=-1;ui_mouse(base);CHECK(display_count==2);
    cursor[0]=120;ui_mouse(base);CHECK(display_count==-1);
    width=1280;height=720;ui_mouse(base);CHECK(display_count==-1);
    focus=0;ui_mouse(base);CHECK(display_count==2);
    /* Preserve a cursor that was already hidden by another owner. */
    display_count=-3;focus=1024;ui_mouse(base);CHECK(display_count==-4);
    focus=0;ui_mouse(base);CHECK(display_count==-3);
#endif
    __asm__ volatile("int $0x80" : : "a"(1),"b"(fail));__builtin_unreachable();
}
