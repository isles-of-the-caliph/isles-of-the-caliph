/* Executes the real PIC extension at an arbitrary Linux i386 address, with
 * mocked engine/Win32 imports. No game process or game files are involved. */
#define ISLES_RUNTIME
#include "extension_loader.c"
#include "runtime_symbols.h"
#include "mod_rules.h"
#include "mod_menu.h"
#include "shortcuts.h"
#include "preview_payload.h"
static unsigned char script[0x1a0000];
static unsigned char allocation[65536] __attribute__((aligned(4096)));
static int key_values[20],screen[3]={640*1024,360*1024,0};
static int failures,draws,quads,freed,corrupt,missing,timer_draws;
static U ticks;
static int font_calls;
static void text_mode(const char *name,int mode,int height,int alpha){
    if(!name || name[0]!='A' || mode || height!=15360 || alpha!=102400)failures++;
    font_calls++;
}
static unsigned char enemy[600];
static void *current_enemy=enemy;
#define CHECK(x) do{if(!(x))failures++;}while(0)
static int __attribute__((stdcall)) open_file(char *p,U access,U share,void *security,U mode,U flags,U template){
    (void)access;(void)share;(void)security;(void)mode;(void)flags;(void)template;
    if(p[0]!='i')return -1;
    const char expected[]="isles.bin";for(int i=0;i<10;i++)CHECK(p[i]==expected[i]);
    return missing?-1:7;
}
static U __attribute__((stdcall)) file_size(U file,void *high){(void)high;CHECK(file==7);return sizeof(preview_payload);}
static void * __attribute__((stdcall)) allocate(void *at,U size,U type,U protection){
    CHECK(!at && size==65536 && type==0x3000 && protection==4);
    /* Reset protection after a prior case. */
    int rc;__asm__ volatile("int $0x80":"=a"(rc):"0"(125),"b"(allocation),"c"(65536),"d"(7):"memory");CHECK(rc==0);
    for(U i=0;i<65536;i++)allocation[i]=0;return allocation;
}
static int __attribute__((stdcall)) read_file(U file,void *buffer,U size,U *got,void *overlapped){
    (void)overlapped;CHECK(file==7 && size==sizeof(preview_payload));
    for(U i=0;i<size;i++)((unsigned char *)buffer)[i]=preview_payload[i];
    if(corrupt)((unsigned char *)buffer)[corrupt==2?12:40]^=1;*got=size;return 1;
}
static int __attribute__((stdcall)) close_file(U file){CHECK(file==7);return 1;}
static int __attribute__((stdcall)) release(void *p,U n,U flags){CHECK(p==allocation && !n && flags==0x8000);freed++;return 1;}
static int __attribute__((stdcall)) protect(void *p,U n,U flags,U *old){
    CHECK(p==allocation && n==49152 && (flags==0x20 || flags==0x40));*old=4;
    int rc;__asm__ volatile("int $0x80":"=a"(rc):"0"(125),"b"(p),"c"(n),"d"(flags==0x20?5:7):"memory");return rc==0;
}
static int __attribute__((stdcall)) flush(U process,void *p,U n){CHECK(process==~0u && p==allocation && n==sizeof(preview_payload));return 1;}
static void draw_text(const char *text,int x,int y,void *color){CHECK(text && x>=0 && y>=0 && color);++draws;if(text[0]>='0' && text[0]<='9' && text[2]==':')++timer_draws;}
static void draw_quad(void *a,void *b,void *c,void *d,void *e,void *f,int alpha,int angle){
    (void)a;(void)b;(void)c;(void)d;(void)e;(void)f;CHECK(alpha==102400 && angle==0);++quads;
}
static U __attribute__((stdcall)) tick_count(void){return ticks;}
static int window=1,cursor_x=20,cursor_y=20;
static int __attribute__((stdcall)) rect(int h,int *r){(void)h;r[0]=r[1]=0;r[2]=640;r[3]=360;return 1;}
static int __attribute__((stdcall)) cursor(int *p){p[0]=cursor_x;p[1]=cursor_y;return 1;}
static int __attribute__((stdcall)) client(int h,int *p){(void)h;(void)p;return 1;}
static void bind(char *base,int offset,int n){V(offset)=(U)&key_values[n];}
void _start(void){
    char *base=(char *)script;Loader *s=LOADER(base);
    V(0x2555c)=(U)open_file;V(0x25a04)=(U)file_size;V(0x264c0)=(U)allocate;
    V(0x26068)=(U)read_file;V(0x25490)=(U)close_file;V(0x264c8)=(U)release;
    V(0x264d4)=(U)protect;V(0x25850)=(U)flush;
    V(0x26b34)=(U)text_mode;V(0x25c80)=(U)tick_count;V(0x26b30)=(U)draw_text;V(0x26b2c)=(U)draw_quad;
    bind(base,0x2afb0,0);bind(base,0x27d68,1);bind(base,0x27d40,2);
    bind(base,0x27d18,3);bind(base,0x27d0c,4);bind(base,0x27d10,5);
    bind(base,0x27d14,6);bind(base,0x27d38,7);
    V(0x29034)=(U)screen;V(0x272e0)=1024;V(0x28680)=102400;
    key_values[0]=1024;
    extension_tick(base,0);CHECK(!s->error && s->calls==1 && !s->menu_open && !draws);
    key_values[1]=1024;extension_tick(base,0);
    CHECK(s->menu_open && V(0x2803c)==10240 && draws>5 && quads>=1);
    key_values[1]=0;extension_tick(base,0);key_values[2]=1024;extension_tick(base,0);
    CHECK(!s->menu_open && !V(0x2803c));
    key_values[2]=0;extension_tick(base,0);V(0x2803c)=4096;
    key_values[1]=1024;extension_tick(base,0);CHECK(s->menu_open);
    key_values[1]=0;extension_tick(base,0);key_values[2]=1024;extension_tick(base,0);
    CHECK(!s->menu_open && V(0x2803c)==4096);
    V(0x2803c)=0;key_values[2]=0;extension_tick(base,0);
    IslesProfile *p=(IslesProfile *)(allocation+R_profile);
    IslesMenu *m=(IslesMenu *)(allocation+R_menu);
    CHECK(p->settings.features==127 && !p->penalty_ms && !timer_draws);
    key_values[1]=1024;extension_tick(base,0);key_values[1]=0;extension_tick(base,0);
    key_values[7]=1024;extension_tick(base,0);CHECK(!(p->settings.features&3));
    key_values[7]=0;extension_tick(base,0);
    key_values[4]=1024;extension_tick(base,0);CHECK(m->row==8);
    key_values[4]=0;extension_tick(base,0);
    key_values[3]=1024;extension_tick(base,0);CHECK(m->row==0);
    key_values[3]=0;extension_tick(base,0);
    key_values[7]=1024;extension_tick(base,0);CHECK((p->settings.features&3)==3);
    key_values[7]=0;extension_tick(base,0);
    V(0x27308)=(U)&window;V(0x25908)=(U)rect;V(0x2597c)=(U)cursor;V(0x26104)=(U)client;
    bind(base,0x2809c,8);bind(base,0x27d74,9);bind(base,0x27db4,10);
    m->row=2;cursor_x=335;cursor_y=ISLES_ROW_Y+17;key_values[8]=1024;extension_tick(base,0);
    CHECK(p->settings.sensitivity_milli==1);
    cursor_x=515;extension_tick(base,0);CHECK(p->settings.sensitivity_milli==2000);
    cursor_x=999;extension_tick(base,0);CHECK(p->settings.sensitivity_milli==2000);
    key_values[8]=0;extension_tick(base,0);
    m->row=4;cursor_x=335;cursor_y=ISLES_ROW_Y+2*29+17;key_values[8]=1024;extension_tick(base,0);
    CHECK(p->settings.pitch_limit==0);
    cursor_x=425;extension_tick(base,0);CHECK(p->settings.pitch_limit==40);
    cursor_x=515;extension_tick(base,0);CHECK(p->settings.pitch_limit==80);
    cursor_x=999;extension_tick(base,0);CHECK(p->settings.pitch_limit==80);
    key_values[8]=0;extension_tick(base,0);
    cursor_x=20;cursor_y=20;m->page=1;m->row=0;
    key_values[7]=1024;extension_tick(base,0);CHECK(m->binding==1);
    key_values[7]=0;extension_tick(base,0);
    key_values[10]=1024;extension_tick(base,0);CHECK(m->binding==1 && p->settings.flight_key==0);
    key_values[10]=0;extension_tick(base,0);
    key_values[9]=1024;extension_tick(base,0);CHECK(!m->binding);
    CHECK(isles_shortcuts[p->settings.flight_key].offset==0x27d74);
    key_values[9]=0;extension_tick(base,0);
    m->row=1;key_values[7]=1024;extension_tick(base,0);CHECK(m->binding==2);
    key_values[7]=0;extension_tick(base,0);key_values[2]=1024;extension_tick(base,0);
    CHECK(!m->binding && m->open && p->settings.lighting_key==1);
    key_values[2]=0;extension_tick(base,0);
    key_values[7]=0;extension_tick(base,0);m->page=2;m->row=0;V(0x28680)=98*1024+512;
    key_values[7]=1024;extension_tick(base,0);CHECK(V(0x28680)==99*1024+512 && p->penalty_ms==60000 && timer_draws);
    ticks+=500;extension_tick(base,0);CHECK(p->penalty_ms==60000); /* held key, menu pause */
    key_values[7]=0;key_values[2]=1024;extension_tick(base,0);key_values[2]=0;extension_tick(base,0);
    ticks+=500;extension_tick(base,0);CHECK(p->penalty_ms==59500);
    key_values[0]=0;ticks+=500;extension_tick(base,0);CHECK(p->penalty_ms==59500);
    key_values[0]=1024;ticks+=500;extension_tick(base,0);CHECK(p->penalty_ms==59500);
    p->penalty_ms=1;ticks+=2;extension_tick(base,0);CHECK(!p->penalty_ms);
    int timer_before=timer_draws;extension_tick(base,0);CHECK(timer_draws==timer_before);
    /* HP and stamina share the same actual movement penalty, including caps. */
    key_values[1]=1024;extension_tick(base,0);key_values[1]=0;extension_tick(base,0);
    m->page=ISLES_ASSISTANCE;m->row=0;V(0x28680)=100*1024;
    key_values[7]=1024;extension_tick(base,0);CHECK(!p->penalty_ms);
    key_values[7]=0;extension_tick(base,0);V(0x28680)=90*1024;
    key_values[7]=1024;extension_tick(base,0);CHECK(p->penalty_ms==60000 && V(0x28680)==91*1024 && V(0x1966c0-0x45+40));
    key_values[7]=0;extension_tick(base,0);m->row=1;V(0x27ff0)=100*1024;V(0x2869c)=80*1024;
    key_values[7]=1024;extension_tick(base,0);CHECK(p->penalty_ms==120000 && V(0x2869c)==81*1024 && V(0x1966c0-0x45+40));
    key_values[7]=0;extension_tick(base,0);V(0x2869c)=100*1024;
    key_values[7]=1024;extension_tick(base,0);CHECK(p->penalty_ms==120000);
    key_values[7]=0;extension_tick(base,0);
    /* Actual held Enter dispatches all three boosts, at most twice a second. */
    for(int row=0;row<3;row++){
        int offset=row==0?0x28680:row==1?0x2869c:0x28698;
        m->row=row;p->penalty_ms=0;V(0x28680)=50*1024;V(0x2869c)=50*1024;V(0x28698)=50*1024;
        key_values[7]=1024;extension_tick(base,0);CHECK(p->penalty_ms==60000);
        ticks+=999;extension_tick(base,0);CHECK(p->penalty_ms==60000);
        ticks++;extension_tick(base,0);CHECK(p->penalty_ms==120000);
        for(int interval=900;interval>=500;interval-=100){ticks+=interval;extension_tick(base,0);}
        CHECK(p->penalty_ms==420000);
        ticks+=499;extension_tick(base,0);CHECK(p->penalty_ms==420000);
        ticks++;extension_tick(base,0);CHECK(p->penalty_ms==480000);
        CHECK(V(offset)==58*1024);
        key_values[0]=0;ticks+=1000;extension_tick(base,0);CHECK(p->penalty_ms==480000);
        key_values[0]=1024;extension_tick(base,0);CHECK(p->penalty_ms==480000);
        key_values[7]=0;extension_tick(base,0);
    }
    /* Cleanse dispatch, no repeat on hold, and full-resource no-op. */
    m->row=3;p->penalty_ms=0;V(0x28694)=123*1024;V(0x28678)=23*1024;
    V(0x28684)=512;V(0x286a4)=900;V(0x269c4)=1024;V(0x269b8)=2048;
    V(0x286b8)=V(0x26a9c)=5000;V(0x27ff0)=50*1024;V(0x2869c)=10*1024;
    key_values[7]=1024;extension_tick(base,0);
    CHECK(!V(0x28694) && !V(0x28678) && !V(0x28684) && !V(0x286a4));
    CHECK(!V(0x269c4) && !V(0x269b8) && !V(0x286b8) && !V(0x26a9c));
    CHECK(V(0x27ff0)==102400 && V(0x2869c)==102400 && p->penalty_ms==60000);
    CHECK(V(0x286bc)==60416 && V(0x26aa0)==60416 && V(0x29428)==1536);
    V(0x269a4)=9*1024;V(0x26998)=10*1024;V(0x269a0)=123;V(0x286bc)=0;
    key_values[7]=0;extension_tick(base,0);key_values[7]=1024;extension_tick(base,0);
    CHECK(!V(0x269a4) && !V(0x26998) && !V(0x269a0) && V(0x286bc)==60416 && p->penalty_ms==60000);
    V(0x28694)=1024;ticks+=2000;extension_tick(base,0);CHECK(V(0x28694)==1024 && p->penalty_ms==60000);
    key_values[7]=0;extension_tick(base,0);key_values[7]=1024;extension_tick(base,0);
    CHECK(!V(0x28694) && p->penalty_ms==120000);
    key_values[7]=0;extension_tick(base,0);key_values[7]=1024;extension_tick(base,0);CHECK(p->penalty_ms==120000);
    key_values[7]=0;extension_tick(base,0);
    m->page=ISLES_WORLD;m->clock_adjusted=0;
    V(0x2a498)=0;V(0x2a484)=-1024;extension_tick(base,0);
    CHECK(m->clock_hour==18 && m->clock_minute==0);
    m->row=3;key_values[5]=1024;extension_tick(base,0);
    CHECK(m->clock_hour==17 && m->clock_base_hour==18 && m->clock_adjusted);
    key_values[5]=0;V(0x2a498)=10240;extension_tick(base,0);CHECK(m->clock_hour==17);
#ifdef ISLES_DEBUG_TRAVEL
    /* Debug destinations require Enter/click, not horizontal navigation.
       A missing native frame defers loading until a real player callback. */
    m->page=4;m->row=0;
    key_values[5]=1024;extension_tick(base,0);CHECK(m->open);
    key_values[5]=0;extension_tick(base,0);
    key_values[6]=1024;extension_tick(base,0);CHECK(m->open);
    key_values[6]=0;extension_tick(base,0);
    V(0x2868c)=1024;key_values[7]=1024;extension_tick(base,0);CHECK(m->open);
    key_values[7]=0;extension_tick(base,0);V(0x2868c)=0;
    V(0x196690-0x45+12)=1024;key_values[7]=1024;extension_tick(base,0);CHECK(m->open);
    key_values[7]=0;extension_tick(base,0);V(0x196690-0x45+12)=0;
    key_values[7]=1024;extension_tick(base,0);CHECK(!m->open);
    extension_tick(base,0);CHECK(!m->open);
    key_values[7]=0;extension_tick(base,0);
#endif
    U *h=(U *)allocation;int target=0;
    ((void (*)(char *,char *,int))(allocation+h[11]))(base,(char *)&target,2);
    CHECK(p->settings.features==127 && !p->completed && !p->penalty_ms);
    target=3*1024;((void (*)(char *,char *,int))(allocation+h[11]))(base,(char *)&target,4);CHECK(!p->completed);
    target=4*1024;((void (*)(char *,char *,int))(allocation+h[11]))(base,(char *)&target,4);CHECK(p->completed);
    V(0x2825c)=(U)&current_enemy;*(int *)(enemy+148)=13*1024;*(int *)(enemy+152)=4*1024;
    *(int *)(enemy+148+99*4)=1024;
    ((void (*)(char *,char *,int))(allocation+h[11]))(base,(char *)&target,7);CHECK(!p->defeated[0]);
    *(int *)(enemy+148+99*4)=0;
    ((void (*)(char *,char *,int))(allocation+h[11]))(base,(char *)&target,7);CHECK(p->defeated[0]==8);
    p->god_mode=1;p->penalty_ms=60000;extension_tick(base,0);CHECK(!p->penalty_ms && p->defeated[0]==8);


    CHECK(font_calls==1); /* Regular weight and resolution-cached setup. */
    s->magic=0;corrupt=1;extension_tick(base,0);CHECK(s->error==3 && freed==1 && !s->module);
    s->magic=0;corrupt=2;extension_tick(base,0);CHECK(s->error==3 && freed==2 && !s->module);
    s->magic=0;corrupt=0;missing=1;extension_tick(base,0);CHECK(s->error==1 && !s->module);
    __asm__ volatile("int $0x80"::"a"(1),"b"(failures?1:0));__builtin_unreachable();
}
