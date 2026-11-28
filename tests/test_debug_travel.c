#include <assert.h>
#include <string.h>
#include "mod_menu.h"
extern int debug_travel(char *,int);
static char image[0x1a0000];
static int calls, expected;
static const int levels[]={0x34adc,0x34b88,0x34bdc,0x34c48,0x34ca0,0x34d00,0x34d64,0x34dc4};
#define AT(n) (*(int *)(image+(n)))
static void clear(void){assert(calls==0);calls=1;assert(AT(0x29434)==1024);assert(AT(0x2827c)==1024);assert(AT(0x27eac)==1024);assert(AT(0x28534)==0);}
static void load(const char *path){assert(calls==1);assert(path==image+levels[expected]);calls=2;}
static void ready(void){memset(image,0,sizeof(image));AT(0x26c10)=1;AT(0x28680)=102400;AT(0x160)=(int)clear;AT(0x614)=(int)load;calls=0;}
static int labels;
static void text(void *ctx,int x,int y,const char *s,int sel,int disabled){(void)ctx;(void)x;(void)y;(void)sel;assert(strlen(s)<96);if(!strcmp(s,"Sadaqah Town")||!strcmp(s,"Al-Hadid")){assert(!disabled);labels++;}}
static void background(void *ctx,int x,int y,int w,int h){(void)ctx;(void)x;(void)y;(void)w;(void)h;}
int main(void){
    IslesProfile p;IslesMenu m={0};IslesResources r={99,100,99,100,0};
    isles_defaults(&p,1,2);isles_menu_open(&m,&p);m.page=3;m.row=8;
    isles_menu_activate(&m,&p,&r,1);assert(m.page==4);
    for(int i=0;i<8;i++){
        m.row=i;assert(isles_menu_selectable(&m,i));
        assert(isles_menu_hit(&m,isles_menu_row_x(&m,i)+2,isles_menu_row_y(&m,i)+2)==i);
        IslesRequest q=isles_menu_activate(&m,&p,&r,1);assert(q.kind==6 && q.value==i);
    }
    IslesPainter paint={0,text,background,0};isles_menu_render(&m,&p,paint);assert(labels==2);
    m.row=8;isles_menu_activate(&m,&p,&r,1);assert(m.page==0);
    isles_menu_activate(&m,&p,&r,-1);assert(m.page==4);
    for(expected=0;expected<8;expected++){ready();assert(debug_travel(image,expected)==1);assert(calls==2);assert(debug_travel(image,expected)==0);assert(calls==2);}
    ready();assert(!debug_travel(image,-1));assert(!debug_travel(image,8));assert(!calls && !AT(0x27eac));
    int offsets[]={0x27eac,0x26c10,0x28680,0x2868c,0x196690-0x45+12,0x160,0x614};
    int values[]={1024,0,0,1024,1024,0,0};
    for(int i=0;i<7;i++){ready();AT(offsets[i])=values[i];assert(!debug_travel(image,0));assert(!calls && !AT(0x29434) && !AT(0x2827c));}
    ready();AT(0x28680)=-1024;assert(!debug_travel(image,0));assert(!calls);
    return 0;
}
