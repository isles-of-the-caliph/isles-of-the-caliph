#include "native_spawn.c"
static unsigned char script[0x30000],player[600],surface[600],contact[100],spawned[600],occupant[600];
static char *hit=contact,*actor;
static int initialized;
static void native_action(void){initialized++;}
static SpawnVec target;
static int blocked,occupied,created,failed;
#define CHECK(x) do{if(!(x))failed++;}while(0)
static void rotate(SpawnVec *v,SpawnVec *a){(void)v;(void)a;}
static int trace(SpawnVec *a,SpawnVec *b,int flags){
 (void)flags;
 if(a->x==b->x && a->y==b->y && a->z>b->z){target=*b;target.z=0;return 1024;}
 return blocked?1024:0;
}
static char *next(char *e){return !e?(occupied?(char *)occupant:created?(char *)spawned:0):0;}
static char *create(const char *name,SpawnVec *where,void *action){
 CHECK(name[0]=='m' && where->x==56*1024 && where->y==8*1024 && where->z==1024 && action!=0);
 created++;actor=(char *)spawned;((void (*)(void))action)();return (char *)spawned;
}
void _start(void){char *base=(char *)script;
 V(S_ent_character)=(int)player;V(S_vec_rotate)=(int)rotate;V(0x267b4)=(int)trace;
 V(0x27368)=(int)&hit;V(0x2a630)=(int)&target;*(char **)(contact+84)=(char *)surface;
 *(int *)(surface+148)=3072;V(0x26c70)=(int)next;V(0x26c1c)=(int)create;V(0x7cc)=(int)native_action;V(S_my)=(int)&actor;
 CHECK(!isles_spawn_native(base,-1) && !isles_spawn_native(base,15));
 blocked=1;CHECK(!isles_spawn_native(base,0) && !created);blocked=0;
 occupied=1;*(int *)(occupant+148)=13*1024;*(int *)(occupant+16)=56*1024;CHECK(!isles_spawn_native(base,0));occupied=0;
 V(S_level_loading)=1024;CHECK(!isles_spawn_native(base,0));V(S_level_loading)=0;
 V(S_player_on_boat)=1024;CHECK(!isles_spawn_native(base,0));V(S_player_on_boat)=0;
 CHECK(isles_spawn_native(base,0) && created==1);
 CHECK(*(int *)(spawned+148)==13*1024 && *(int *)(spawned+152)==1024 && *(int *)(spawned+148+96*4)==1024 && !*(int *)(spawned+148+19*4));
 CHECK(initialized==1);
 __asm__ volatile("int $0x80"::"a"(1),"b"(failed?1:0));__builtin_unreachable();}
