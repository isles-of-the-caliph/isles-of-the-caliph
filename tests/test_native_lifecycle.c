#include "native_options.c"
#include "native_runtime.c"
#include "mod_rules.c"
#include "enemy_catalog.c"
static char script[0x1a0000];
static int failure,loads,saves;
#define CHECK(x) do{if(!(x))failure++;}while(0)
int isles_profile_load(char *base,int target,IslesProfile *p){
 (void)base;loads++;CHECK(target==2);
 isles_defaults(p,123,456);p->completed=1;p->god_mode=1;p->penalty_ms=0;
 p->defeated[0]=8;p->settings.sensitivity_milli=320;return 1;
}
int isles_profile_save(char *base,int target,IslesProfile *p,int rebind){
 (void)base;saves++;CHECK(target==2 && rebind && p->completed && p->god_mode && p->defeated[0]==8);
 p->profile_id_lo=789;return 1;
}
#ifdef ISLES_RUST_FIXTURE
static char lever_args[0xd6c],lever_entity[200];
static int lever_calls;
static void operate_lever(char *target){if(target==lever_entity)lever_calls++;}
#endif
void _start(void){
 char *base=script;int args[3]={2048,0,1024};
 isles_native_event(base,(char *)args,6);
 CHECK(initialized && loading_profile && slot==2 && profile.completed && !SHARED(44));
 isles_native_event(base,(char *)args,3); /* native autosave during load */
 CHECK(saves==1 && profile.profile_id_lo==789);
 isles_native_event(base,(char *)args,1);
 CHECK(loads==1 && !loading_profile && profile.profile_id_lo==789 && profile.settings.sensitivity_milli==320);
 CHECK(profile.defeated[0]==8 && profile.completed && profile.god_mode);
#ifdef ISLES_RUST_FIXTURE
 V(0x650)=(int)operate_lever;*(char **)(lever_args+0xd68)=lever_entity;
 isles_native_event(base,lever_args,10);isles_native_event(base,lever_args,10);
 CHECK(lever_calls==1); /* Native event bridge reads the actual caller-frame slot. */
 isles_native_event(base,(char*)args,6);
 isles_native_event(base,lever_args,10);CHECK(lever_calls==2);
#endif
 __asm__ volatile("int $0x80"::"a"(1),"b"(failure?1:0));__builtin_unreachable();
}
