#define ISLES_RUST_FIXTURE 1
/* C ABI declarations only. All implementation under test is compiled Rust. */
#include "symbols.h"
#include "mod_rules.h"
#include "runtime.h"
#include "mod_menu.h"
#include "profile_codec.h"
#include "native_profile.h"
#include "native_actions.h"
#include "native_options.h"
#include "enemy_catalog.h"
typedef unsigned U;
#define V(o) (*(int *)(base+(o)))
#define P(o) (*(int **)(base+(o)))
#define SHARED(o) V(0x1966c0-0x45+(o))
#define WALK_FLAGS ((262156u|0x80000u|0x200000u)<<10)
#define FLOOR_FLAGS ((1u|4u|8u|0x80000u|0x200000u)<<10)
typedef struct {int x,y,z;} Vec;
typedef Vec OptionsVec;
typedef Vec SpawnVec;
typedef struct {
 int magic,enabled,f8,active,pitch,yaw,entity;
 int light_down,dx,dy,moved,forward,strafe,collision,hitx,hity,hitz;
 int distance;
 int left,right,mx,my,focused,clipped,click,back,ui_context;
 int use_down,bump_timer,door_result,door_target,frame;
} State;
typedef struct {int magic,entity,down,flying,return_valid,x,y,z;} Flight;
#define FLIGHT ((Flight *)(base+0x196690-0x45))
int enemy_melee_range(int,int);
void controller(char *,char *);
int rebind(char *,int,int);
int interaction_trace(char *,Vec *,Vec *,int,int);
int use_trace(char *,Vec *,Vec *,int,int);
void ui_mouse(char *);
int floor_height(char *,int,int,int,int *);
int cross_door(char *,State *,int *);
int world_interaction(char *,State *,int *);
int clear_hull(char *,int,int,int);
int recover_corner(char *,int *);
void walk_axis(char *,int *,Vec,int *);
int dialogue_target(char *);
void isles_native_event(char *,char *,int);
#ifdef ISLES_LIFECYCLE_FIXTURE
extern IslesProfile profile;
extern IslesMenu menu;
extern int initialized,loading_profile,slot;
#endif
