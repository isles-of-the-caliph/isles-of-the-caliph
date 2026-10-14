/* Executes the real PIC extension at an arbitrary Linux i386 address, with
 * mocked engine/Win32 imports. No game process or game files are involved. */
#include "extension_loader.c"
#include "preview_payload.h"
static unsigned char script[0x1a0000];
static unsigned char allocation[65536] __attribute__((aligned(4096)));
static int key_values[20],screen[3]={640*1024,360*1024,0};
static int failures,draws,quads,freed,corrupt,missing;
#define CHECK(x) do{if(!(x))failures++;}while(0)
static int __attribute__((stdcall)) open_file(char *p,U access,U share,void *security,U mode,U flags,U template){
    (void)access;(void)share;(void)security;(void)mode;(void)flags;(void)template;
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
    if(corrupt)((unsigned char *)buffer)[40]^=1;*got=size;return 1;
}
static int __attribute__((stdcall)) close_file(U file){CHECK(file==7);return 1;}
static int __attribute__((stdcall)) release(void *p,U n,U flags){CHECK(p==allocation && !n && flags==0x8000);freed++;return 1;}
static int __attribute__((stdcall)) protect(void *p,U n,U flags,U *old){
    CHECK(p==allocation && n==49152 && flags==0x20);*old=4;
    int rc;__asm__ volatile("int $0x80":"=a"(rc):"0"(125),"b"(p),"c"(n),"d"(5):"memory");return rc==0;
}
static int __attribute__((stdcall)) flush(U process,void *p,U n){CHECK(process==~0u && p==allocation && n==sizeof(preview_payload));return 1;}
static void draw_text(const char *text,int x,int y,void *color){CHECK(text && x>=0 && y>=0 && color);++draws;}
static void draw_quad(void *a,void *b,void *c,void *d,void *e,void *f,int alpha,int angle){
    (void)a;(void)b;(void)c;(void)d;(void)e;(void)f;CHECK(alpha==102400 && angle==0);++quads;
}
static void bind(char *base,int offset,int n){V(offset)=(U)&key_values[n];}
void _start(void){
    char *base=(char *)script;Loader *s=LOADER(base);
    V(0x2555c)=(U)open_file;V(0x25a04)=(U)file_size;V(0x264c0)=(U)allocate;
    V(0x26068)=(U)read_file;V(0x25490)=(U)close_file;V(0x264c8)=(U)release;
    V(0x264d4)=(U)protect;V(0x25850)=(U)flush;
    V(0x26b30)=(U)draw_text;V(0x26b2c)=(U)draw_quad;
    bind(base,0x2afb0,0);bind(base,0x27d68,1);bind(base,0x27d40,2);
    bind(base,0x27d18,3);bind(base,0x27d0c,4);bind(base,0x27d10,5);
    bind(base,0x27d14,6);bind(base,0x27d38,7);
    V(0x29034)=(U)screen;V(0x272e0)=1024;V(0x28680)=102400;
    key_values[0]=1024;
    extension_tick(base,0);CHECK(!s->error && s->calls==1 && !s->menu_open && !draws);
    key_values[1]=1024;extension_tick(base,0);
    CHECK(s->menu_open && V(0x2803c)==10240 && draws>5 && quads==1);
    key_values[1]=0;extension_tick(base,0);key_values[2]=1024;extension_tick(base,0);
    CHECK(!s->menu_open && !V(0x2803c));
    key_values[2]=0;extension_tick(base,0);V(0x2803c)=4096;
    key_values[1]=1024;extension_tick(base,0);CHECK(s->menu_open);
    key_values[1]=0;extension_tick(base,0);key_values[2]=1024;extension_tick(base,0);
    CHECK(!s->menu_open && V(0x2803c)==4096);
    s->magic=0;corrupt=1;extension_tick(base,0);CHECK(s->error==3 && freed==1 && !s->module);
    s->magic=0;corrupt=0;missing=1;extension_tick(base,0);CHECK(s->error==1 && !s->module);
    __asm__ volatile("int $0x80"::"a"(1),"b"(failures?1:0));__builtin_unreachable();
}
