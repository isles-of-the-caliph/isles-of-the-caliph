#include "resource_payload.h"
static unsigned char script[0x1a0000];
volatile unsigned before_flags,after_flags,result_c,result_d;
extern int invoke(char *,void *,int);
__asm__(".text\n.global invoke\ninvoke:\npush %ebx\npush %edi\nmov 12(%esp),%ebx\nmov 16(%esp),%edi\nmov 20(%esp),%eax\ncmp $123,%eax\npushf\npop before_flags\ncall *%edi\npushf\npop after_flags\nmov %ecx,result_c\nmov %edx,result_d\npop %edi\npop %ebx\nret\n");
/* Model the engine's sticky Unicode bit. Exercise the actual loader bridge. */
struct Message {unsigned link[3]; void *chars; int length,flags;};
static unsigned copy_calls;
static struct Message *copy_message(struct Message *dst,struct Message *src){
 dst->flags|=src->flags&64;dst->chars=src->chars;copy_calls++;return dst;
}
extern void invoke_copy(char *,void *,struct Message *,struct Message *);
__asm__(".text\n.global invoke_copy\ninvoke_copy:\npush %ebx\nmov 8(%esp),%ebx\nmov 12(%esp),%eax\npush 20(%esp)\npush 20(%esp)\ncall *%eax\nadd $8,%esp\npop %ebx\nret\n");
/* Execute the actual interaction-range hook with both native continuation destinations. */
volatile int door_frame[100];
static int door_hit[32],door_entity[40];
static int *door_hit_ptr=door_hit;
volatile int door_rejected;
extern int invoke_door(char *,void *,int);
__asm__(".text\n.global invoke_door\ninvoke_door:\n"
 "push %ebx\npush %edi\npush %ebp\nmov 16(%esp),%ebx\nmov 20(%esp),%edi\n"
 "mov 24(%esp),%eax\nmov $door_frame,%ebp\nmov $123,%ecx\nmov $456,%edx\n"
 "cmp $123,%eax\npushf\npop before_flags\ncall *%edi\n"
 "1: movl $0,door_rejected\njmp 3f\n.org 1b+0x6723\n"
 "2: movl $1,door_rejected\n3: pushf\npop after_flags\n"
 "mov %ecx,result_c\nmov %edx,result_d\npop %ebp\npop %edi\npop %ebx\nret\n");
/* Verify lever event routing and the no-module native fallback. */
static unsigned lever_module[12];
static char lever_native_frame[0xd6c];
static int lever_events,lever_native_calls;
static void lever_event(char *base,char *frame,int kind){
 if(base==(char*)script && frame==lever_native_frame && kind==10)lever_events++;
}
static void lever_native(int target){if(target==1234)lever_native_calls++;}
extern void invoke_lever(char *,void *,char *,int);
__asm__(".text\n.global invoke_lever\ninvoke_lever:\npush %ebx\npush %ebp\n"
 "mov 12(%esp),%ebx\nmov 16(%esp),%eax\nmov 20(%esp),%ebp\n"
 "push 24(%esp)\ncall *%eax\nadd $4,%esp\npop %ebp\npop %ebx\nret\n");
#define V(o) (*(int *)(script+(o)))
#define CHECK(x) do{if(!(x))failed++;}while(0)
void _start(void){
 int rc,failed=0;unsigned page=(unsigned)resource_payload&~4095u;
 __asm__ volatile("int $0x80":"=a"(rc):"0"(125),"b"(page),"c"(4096),"d"(5):"memory");CHECK(rc==0);
 V(0x27368)=(int)&door_hit_ptr;door_hit[21]=(int)door_entity;
 int distances[]={0,1024,4607,4608,4609,8191,8192,8193,9216,18432};
 int kinds[]={2,21,13,1};
 for(int k=0;k<4;k++)for(int d=0;d<10;d++){
  door_entity[37]=kinds[k]*1024;
  int rejected=distances[d]>(kinds[k]==2?4608:8192);
  int result=invoke_door((char*)script,(void*)(resource_payload+R_interaction_reach),distances[d]);
  CHECK(door_rejected==rejected && result==(rejected?0:distances[d]));
  CHECK(door_frame[88]==result && before_flags==after_flags && result_c==123 && result_d==456);
 }
 door_hit[21]=0;CHECK(invoke_door((char*)script,(void*)(resource_payload+R_interaction_reach),18432)==18432 && !door_rejected);
 door_hit_ptr=0;CHECK(invoke_door((char*)script,(void*)(resource_payload+R_interaction_reach),18432)==18432 && !door_rejected);
 V(0x650)=(int)lever_native;
 invoke_lever((char*)script,(void*)(resource_payload+R_lever_approach),lever_native_frame,1234);
 CHECK(lever_native_calls==1 && !lever_events);
 lever_module[11]=(unsigned)lever_event-(unsigned)lever_module;
 V(0x1966c0-0x45)=0x49534c32;V(0x1966c0-0x45+4)=(int)lever_module;
 invoke_lever((char*)script,(void*)(resource_payload+R_lever_approach),lever_native_frame,1234);
 CHECK(lever_native_calls==1 && lever_events==1);
 V(0x1966c0-0x45+4)=0;
 struct Message dst={{0},0,0,0xc9},src={{0},"ANSI",0,0x80};
 V(0x29564)=(int)copy_message;
 invoke_copy((char*)script,(void*)(resource_payload+R_message_copy),&dst,&src);
 CHECK(copy_calls==1 && dst.chars==src.chars && dst.flags==0x89);
 src.flags=0xc0;invoke_copy((char*)script,(void*)(resource_payload+R_message_copy),&dst,&src);
 CHECK(copy_calls==2 && dst.flags==0xc9);
 src.flags=0x80;invoke_copy((char*)script,(void*)(resource_payload+R_message_copy),&dst,&src);
 CHECK(copy_calls==3 && dst.flags==0x89);
 V(0x28680)=3072;V(0x2869c)=2048;V(0x28698)=1024;V(0x27ff0)=125*1024;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_read_health_eax),123)==3072);
 CHECK(before_flags==after_flags);
 V(0x1966c0-0x45+44)=1;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_read_health_eax),123)==102400);
 CHECK(before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_read_stamina_ecx),123);CHECK(result_c==125*1024 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_read_silver_edx),123);CHECK(result_d==2147482624 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_write_health),0);CHECK(V(0x28680)==3072 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_write_stamina),0);CHECK(V(0x2869c)==2048);
 invoke((char *)script,(void *)(resource_payload+R_write_silver),0);CHECK(V(0x28698)==1024);
 V(0x1966c0-0x45+44)=0;
 invoke((char *)script,(void *)(resource_payload+R_write_health),1024);CHECK(V(0x28680)==1024);
 V(0x267f0)=2048;V(0x1966c0-0x45+40)=1;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_native_speed),0)==1024 && before_flags==after_flags);
 V(0x1966c0-0x45+40)=0;CHECK(invoke((char *)script,(void *)(resource_payload+R_native_speed),0)==2048);
 __asm__ volatile("int $0x80"::"a"(1),"b"(failed?1:0));__builtin_unreachable();
}
