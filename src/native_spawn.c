#include "enemy_catalog.h"
#include "symbols.h"
#define V(o) (*(int *)(base+(o)))
#define P(o) (*(int **)(base+(o)))
typedef struct {int x,y,z;} SpawnVec;
static int spawn_failure;
static char *spawn_base;
static int pending_index,spawn_busy;
const char *isles_spawn_message(void){
 if(spawn_failure==1)return "Spawning unavailable while loading or sailing";
 if(spawn_failure==2)return "Move to a clear approach before spawning";
 if(spawn_failure==3)return "No walkable floor at the spawn location";
 if(spawn_failure==4)return "Not enough room at the spawn location";
 if(spawn_failure==5)return "Spawn location is occupied";
 if(spawn_failure==7)return "Wait for the previous enemy to initialize";
 if(spawn_failure==6)return "Could not create enemy";
 return "Enemy spawned ahead";
}
/* Native enemies occupy 16-unit grid cells. Keep a one-unit margin
 * inside the cell when checking their footprint, so touching cell-boundary
 * walls does not reject otherwise clear, single-cell corridors. */
static int trace_clear(char *base,SpawnVec a,SpawnVec b){
 int result=((int (*)(SpawnVec *,SpawnVec *,int))V(0x267b4))(&a,&b,(1u|4u|8u|0x80000u|0x200000u)<<10);
 return result<=0;
}
/* Initialize before entering the native action, so it takes its new-enemy
 * path. ent_create may execute the action before returning to its caller. */
static void spawn_action(void){
 char *base=spawn_base;
 char *entity=*(char **)P(S_my);
 if(!entity){spawn_busy=0;return;}
 *(int *)(entity+148)=13*1024;*(int *)(entity+152)=(pending_index+1)*1024;
 *(int *)(entity+148+19*4)=0;
 *(int *)(entity+148+96*4)=1024;
 spawn_busy=0;
 ((void (*)(void))V(0x7cc))();
}
int isles_spawn_native(char *base,int index){
 if(spawn_busy){spawn_failure=7;return 0;}
 spawn_failure=1;
 if(index<0 || index>=ISLES_CATALOG_COUNT || V(S_level_loading) || V(S_player_on_boat))return 0;
 char *player=(char *)P(S_ent_character);if(!player)return 0;
 SpawnVec start={*(int *)(player+16),*(int *)(player+20),*(int *)(player+24)+8192};
 SpawnVec delta={48*1024,0,0},angle={*(int *)(player+28),0,0};
 ((void (*)(SpawnVec *,SpawnVec *))V(S_vec_rotate))(&delta,&angle);
 SpawnVec destination={(start.x+delta.x & ~16383)+8192,
                       (start.y+delta.y & ~16383)+8192,start.z};
 spawn_failure=2;
 if(!trace_clear(base,start,destination))return 0;
 SpawnVec floor_from=destination,floor_to=destination;floor_from.z+=8192;floor_to.z-=32768;
 int hit=((int (*)(SpawnVec *,SpawnVec *,int))V(0x267b4))(&floor_from,&floor_to,(1u|4u|8u|0x80000u|0x200000u)<<10);
 char *contact=*(char **)P(0x27368),*surface=contact?*(char **)(contact+84):0;
 spawn_failure=3;
 if(hit<=0 || !surface)return 0;
 int category=*(int *)(surface+148);
 if(category!=3072 && category!=5120)return 0;
 destination.z=((SpawnVec *)P(0x2a630))->z+1024;
 spawn_failure=4;
 for(int height=1024;height<=16384;height+=7168){
  SpawnVec middle=destination;middle.z+=height;
  for(int i=0;i<8;i++){
   SpawnVec edge=middle;
   edge.x+=(i<2?(i?7168:-7168):i<4?0:(i&1)?7168:-7168);
   edge.y+=(i<2?0:i<4?(i==3?7168:-7168):(i&2)?7168:-7168);
   if(!trace_clear(base,middle,edge))return 0;
  }
 }
 spawn_failure=5;
 char *other=0;int visited=0;
 while((other=((char *(*)(char *))V(0x26c70))(other))){
  if(++visited>4096)return 0;
  int type=*(int *)(other+148);
  if(type==3072 || type==5120 || type==0 || type==1024)continue;
  int dx=*(int *)(other+16)-destination.x,dy=*(int *)(other+20)-destination.y;
  int dz=*(int *)(other+24)-destination.z;
  if(dx>-16384 && dx<16384 && dy>-16384 && dy<16384 && dz>-16384 && dz<16384)return 0;
 }
 spawn_failure=6;
 spawn_base=base;pending_index=index;spawn_busy=1;
 char *entity=((char *(*)(const char *,SpawnVec *,void *))V(0x26c1c))
     (index==14?"squid_monster.mdl":"monster.mdl",&destination,(void *)spawn_action);
 if(!entity){spawn_busy=0;return 0;}
 spawn_failure=0;return 1;
}
