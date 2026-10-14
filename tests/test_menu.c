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
static void redraw(void) {redraws++;}
static void inventory(int a,int b,int c,int d,int e,int f) {redraws++;}
void _start(void) {
    char *base=memory;
    P(S_window_focus)=&focus;P(S_mouse_left)=&left;P(S_mouse_right)=&right;
    P(S_hWnd)=&hwnd;P(S_enable_mouse)=&enabled;P(S_mouse_mode)=&mode;
    P(S_mouse_map)=&map;V(S_mouse_arrow)=arrow;P(S_mouse_pos)=(int *)&pos;P(0x280cc)=(int *)&spot;
    V(S_GetForegroundWindow)=(int)fg;V(S_GetClientRect)=(int)rect;
    V(S_ClientToScreen)=(int)origin;V(S_ClipCursor)=(int)clip;V(S_GetCursorPos)=(int)cursorpos;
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
    __asm__ volatile("int $0x80" : : "a"(1),"b"(fail));__builtin_unreachable();
}
