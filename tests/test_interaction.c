#include "controller.c"
static char memory[0x196780],hit_data[128],npc[200],wall[200],door[200],enemy[200];
static char *hit_ptr=hit_data;
static int angle,calls,scenario,fail;
#define CHECK(x) do {if(!(x))fail++;}while(0)
static void rotate_test(Vec *v,Vec *a){angle=a->x;v->x=18432;v->y=0;}
static int trace_test(Vec *a,Vec *b,int flags){
 calls++;CHECK(flags==123 && b->x-a->x==18432 && b->z==a->z);
 char *target=wall;
 if(scenario==1 || (scenario==0 && angle==110*1024))target=npc;
 if(scenario==2)target=door;
 if(scenario==3)target=enemy;
 if(scenario==4)target=0;
 *(char **)(hit_data+84)=target;
 *(int *)(hit_data+4)=angle; /* all trace state must belong to selected ray */
 return angle;
}
void _start(void){
 char *base=memory;Vec from={1024,2048,3072},to;
 P(0x27368)=(int *)&hit_ptr;V(S_vec_rotate)=(int)rotate_test;V(0x267b4)=(int)trace_test;
 *(int *)(npc+148)=21*1024;*(int *)(wall+148)=1024;
 *(int *)(door+148)=2048;*(int *)(enemy+148)=13*1024;
 int result=use_trace(base,&from,&to,123,100*1024);
 CHECK(result==110*1024 && *(char **)(hit_data+84)==npc && calls==5);
 scenario=1;calls=0;CHECK(use_trace(base,&from,&to,123,100*1024)==100*1024 && calls==1);
 scenario=2;calls=0;use_trace(base,&from,&to,123,100*1024);CHECK(calls==1 && *(char **)(hit_data+84)==door);
 scenario=3;calls=0;use_trace(base,&from,&to,123,100*1024);CHECK(calls==1 && *(char **)(hit_data+84)==enemy);
 scenario=4;calls=0;use_trace(base,&from,&to,123,100*1024);CHECK(calls==8 && *(int *)(hit_data+4)==100*1024 && !*(char **)(hit_data+84));
 scenario=5;calls=0;use_trace(base,&from,&to,123,100*1024);CHECK(calls==8 && *(char **)(hit_data+84)==wall);
 CHECK(!dialogue_target(enemy));*(int *)(npc+148)=84*1024;CHECK(dialogue_target(npc));
 __asm__ volatile("int $0x80"::"a"(1),"b"(fail));
}
