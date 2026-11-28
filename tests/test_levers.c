#include <assert.h>
#define INT_MAX __INT_MAX__
#define INT_MIN (-INT_MAX-1)
static unsigned char data[0x30000],player[32],a[200],b[200];
#undef V
#define V(o) (*(int *)(data+(o)))
#define X(e) (*(int *)((e)+16))
#define Y(e) (*(int *)((e)+20))
extern void lever_use(char *,char *);
extern void lever_frame(char *);
extern void lever_reset(void);
static int calls,r;
static void operate(char *entity){calls++;lever_use((char*)data,entity); /* reentrant repeat stays latched */}
static void tick(void){lever_frame((char*)data);}
static void use(char *entity){lever_use((char*)data,entity);}
int main(void){
 V(0x26c10)=(int)player;V(0x650)=(int)operate;
 lever_reset();use((char*)a);assert(calls==1);
 for(int i=0;i<100;i++){tick();use((char*)a);}assert(calls==1);
 X(player)=16*1024-1;tick();X(player)=0;tick();use((char*)a);assert(calls==1);
 X(player)=16*1024;tick();X(player)=0;tick();use((char*)a);assert(calls==2);
 /* A second nearby lever does not release the first one's latch. */
 X(b)=1024;use((char*)b);use((char*)a);use((char*)b);assert(calls==3);
 X(player)=Y(player)=11*1024;tick();X(player)=Y(player)=0;tick();use((char*)a);assert(calls==3);
 X(player)=Y(player)=12*1024;tick();X(player)=Y(player)=0;tick();use((char*)a);assert(calls==4);
 /* Map/load invalidation does not reuse stale entity pointers. */
 V(0x27eac)=1024;tick();V(0x27eac)=0;use((char*)a);assert(calls==5);
 V(0x26c10)=0;tick();V(0x26c10)=(int)player;use((char*)a);assert(calls==6);
 lever_reset();use((char*)a);assert(calls==7);
 /* Rearming measures distance from the lever, not the first approach point. */
 lever_reset();X(a)=10*1024;X(player)=14*1024;use((char*)a);assert(calls==8);
 X(player)=25*1024;tick();X(player)=14*1024;tick();use((char*)a);assert(calls==8);
 X(player)=26*1024;tick();X(player)=14*1024;tick();use((char*)a);assert(calls==9);
 lever_reset();X(a)=INT_MIN;use((char*)a);X(player)=INT_MAX;tick();use((char*)a);assert(calls==11);
 use(0);assert(calls==11);
 lever_reset();X(a)=X(player)=0;V(0x27df0)=(int)&r;tick();use((char*)a);assert(calls==12);
 r=1024;tick();use((char*)a);assert(calls==13); /* fresh R bypasses latch */
 for(int i=0;i<100;i++){tick();use((char*)a);}assert(calls==13); /* held R */
 r=0;tick();use((char*)a);assert(calls==13); /* latch stays armed */
 r=1024;tick();use((char*)a);assert(calls==14);
 r=0;tick();r=1024;tick();tick();use((char*)a);assert(calls==14); /* no queued press */
 r=0;tick();X(player)=16*1024;tick();X(player)=0;tick();use((char*)a);assert(calls==15);
 r=1024;tick();lever_reset();use((char*)a);use((char*)a);assert(calls==16);
 return 0;
}
