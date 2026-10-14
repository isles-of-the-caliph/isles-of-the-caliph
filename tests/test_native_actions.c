#include <assert.h>
#include "native_actions.h"
static int state[0x30000/4];
#define V(n) state[(n)/4]
int main(void){
 IslesProfile p;isles_defaults(&p,1,1);int v=98*1024+512;
 assert(isles_boost_native(&p,&v,102400,ISLES_HP,1));assert(v==99*1024+512 && p.penalty_ms==60000);
 assert(isles_boost_native(&p,&v,102400,ISLES_HP,1));assert(v==102400 && p.penalty_ms==120000);
 assert(!isles_boost_native(&p,&v,102400,ISLES_HP,1));assert(p.penalty_ms==120000);
 v=512;assert(isles_boost_native(&p,&v,102400,ISLES_STAMINA,1));assert(v==1536);
 for(int i=0;i<30;i++)assert(isles_boost_native(&p,&v,0,ISLES_SILVER,1));
 assert(p.penalty_ms==900000);
 int before=v;assert(!isles_boost_native(&p,&v,0,ISLES_SILVER,0));assert(v==before);
 v=2147483640;assert(!isles_boost_native(&p,&v,0,ISLES_SILVER,1));assert(v==2147483640);
 isles_complete(&p);isles_set_god(&p,1);v=1024;assert(!isles_boost_native(&p,&v,102400,ISLES_HP,1));assert(!p.penalty_ms);
 isles_defaults(&p,1,1);V(0x28680)=42*1024;V(0x28698)=17*1024;
 int ailments[]={0x28694,0x28678,0x28684,0x286a4,0x269c4,0x269b8};
 int variants[]={1,2,3,12,13,23,123};
 for(int n=0;n<7;n++){
  for(int i=0;i<6;i++)V(ailments[i])=variants[n]*1024;
  V(0x286b8)=V(0x26a9c)=1234;V(0x27ff0)=50*1024;V(0x2869c)=10*1024;
  assert(isles_cleanse_native(&p,(char *)state));
  for(int i=0;i<6;i++)assert(!V(ailments[i]));
  assert(!V(0x286b8) && !V(0x26a9c));
  assert(V(0x27ff0)==102400 && V(0x2869c)==102400);
  assert(V(0x28680)==42*1024 && V(0x28698)==17*1024);
  assert(p.penalty_ms==(unsigned)(n+1)*60000);
 }
 int caches[]={0x269a4,0x269a8,0x269ac,0x26994,0x26998,0x2699c,0x269a0,0x286b8,0x26a9c};
 for(int i=0;i<9;i++)V(caches[i])=1234;
 V(0x286bc)=123;V(0x26aa0)=456;V(0x29430)=789;V(0x29428)=512;
 V(0x269b0)=765;V(0x269bc)=512;V(0x269c8)=512;V(0x2942c)=102;
 assert(isles_cleanse_native(&p,(char *)state)==2);assert(p.penalty_ms==420000);
 for(int i=0;i<9;i++)assert(!V(caches[i]));
 assert(V(0x286bc)==60416 && V(0x26aa0)==60416 && V(0x29430)==60416 && V(0x29428)==1536);
 assert(V(0x269b0)==765 && V(0x269bc)==512 && V(0x269c8)==512 && V(0x2942c)==102);
 assert(!isles_cleanse_native(&p,(char *)state));assert(p.penalty_ms==420000);
 p.penalty_ms=890000;V(0x2869c)=0;assert(isles_cleanse_native(&p,(char *)state));assert(p.penalty_ms==900000);
 V(0x28680)=0;V(0x28694)=1024;assert(!isles_cleanse_native(&p,(char *)state));assert(V(0x28694)==1024);
 V(0x28680)=1024;isles_complete(&p);isles_set_god(&p,1);
 assert(isles_cleanse_native(&p,(char *)state));assert(!p.penalty_ms && !V(0x28694));
 for(int hour=0;hour<24;hour++){int z,d;assert(isles_clock_phase(hour,&z,&d));assert(z>-204800 && z<204800);
  int minutes=(d==1024?z+204800:204800-z)*18/10240;assert(minutes>=hour%12*60-1 && minutes<=hour%12*60+1);
 }
 for(int minute=0;minute<1440;minute++){int z,d;assert(isles_clock_phase_minutes(minute,&z,&d));assert(isles_clock_minutes(z,d)==minute);}
 int z=1,d=2;assert(!isles_clock_phase(24,&z,&d));assert(z==1 && d==2);
 return 0;
}
