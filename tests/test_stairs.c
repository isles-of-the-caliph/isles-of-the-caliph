#include "controller.c"
static char memory[0x196780],entity[1024],floor_entity[200],wall[200],hit[128];
static char *hit_ptr=hit;
static Vec target;
static int you,fail,ceiling,step_height=4096,step_type=5120;
#define CHECK(x) do{if(!(x))fail++;}while(0)
static int trace(Vec *from,Vec *to,int flags){
 *(char **)(hit+84)=0;
 if(from->z==to->z)return 0;
 if(to->z>from->z){if(ceiling){*(char **)(hit+84)=wall;return 1;}return 0;}
 int z=from->y>=0?step_height:0;
 if(z>from->z || z<to->z)return 0;
 *(int *)(floor_entity+148)=from->y>=0?step_type:3072;
 *(char **)(hit+84)=floor_entity;target.z=z;
 return from->z-z+1;
}
static int move(void *p,Vec *rel,Vec *axis,int flags){
 int *q=(int *)((char *)p+16);you=0;
 if(axis->y>0 && q[1]+axis->y+1024>=0 && q[2]<step_height){you=(int)floor_entity;return 0;}
 q[0]+=axis->x;q[1]+=axis->y;return 512;
}
static void reset(void){*(int *)(entity+16)=0;*(int *)(entity+20)=-1536;*(int *)(entity+24)=0;}
void _start(void){
 char *base=memory;P(0x27368)=(int *)&hit_ptr;P(0x2a630)=(int *)&target;P(0x2afcc)=&you;
 V(0x267b4)=(int)trace;V(S_c_move)=(int)move;Vec axis={0,512,0};int collision=0;
 reset();walk_axis(base,(int *)entity,axis,&collision);CHECK(*(int *)(entity+20)==-1024);
 walk_axis(base,(int *)entity,axis,&collision);walk_axis(base,(int *)entity,axis,&collision);
 CHECK(*(int *)(entity+20)==0 && *(int *)(entity+24)==4096);
 axis.y=-512;walk_axis(base,(int *)entity,axis,&collision);CHECK(*(int *)(entity+20)==-512 && *(int *)(entity+24)==0);
 axis.y=512;reset();ceiling=1;walk_axis(base,(int *)entity,axis,&collision);CHECK(*(int *)(entity+20)==-1536 && *(int *)(entity+24)==0);
 ceiling=0;reset();step_type=13*1024;walk_axis(base,(int *)entity,axis,&collision);CHECK(*(int *)(entity+20)==-1536);
 step_type=5120;step_height=12288;reset();walk_axis(base,(int *)entity,axis,&collision);CHECK(*(int *)(entity+20)==-1536);
 __asm__ volatile("int $0x80"::"a"(1),"b"(fail));
}
