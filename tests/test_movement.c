#include "controller.c"
static char memory[0x196780], entity[1400], camera_data[160], frame_data[128];
static int zero,focus=1024,dt=256,w,a,r,lmb,minus,equals,pgup,pgdn,mousemode,enablemouse,you;
static int *camera_ptr=(int *)camera_data;
static Vec mouse,hit;
static int moves,door_sounds,light_calls,simulate_door,wall_test;
static void light_mode(int value) {*(int *)(memory+S_inside)=value-1024;light_calls++;}
static char door_entity[200],wall_entity[200];
static void door_sound(void) {door_sounds++;}
static void stamina(int cost) {}
static int fail,mode,interactions,advances,last_yaw,floor_test,simulate_person,person_in_range=1;
static char floor_entity[200],trace_result[128];
static char *trace_result_ptr=trace_result;
#define CHECK(e) do { if(!(e)) fail++; } while(0)
static void rotate(Vec *v,Vec *angle) {
    last_yaw=angle->x;
    /* A 90-degree rotation supplies independent world-space expectations. */
    int x=v->x;v->x=-v->y;v->y=x;
}
static int move(void *p,Vec *rel,Vec *abs,int flags) {
    CHECK((unsigned)flags==WALK_FLAGS);
    moves++;CHECK(!abs->x || !abs->y);
    CHECK(!rel && abs && *(int *)((char *)p+28)==0);
    CHECK(*(int *)((char *)p+104)==-1024 && *(int *)((char *)p+116)==1024);
    int *y=(int *)((char *)p+20);
    you=123;
    *y+=mode==0 ? -512 : mode==1 ? 512 : 0;
    if(mode==2) *(int *)((char *)p+16)+=512;
    if(mode==3) *(int *)((char *)p+16)-=512;
    if(mode==4) {*(int *)((char *)p+16)+=abs->x;*y+=abs->y;}
    return 512; /* Engine reports positive distance even for a backward push. */
}
static int length(Vec *v) { return (v->x<0?-v->x:v->x)+(v->y<0?-v->y:v->y); }
static int interact(int yaw,int flag) {interactions++;last_yaw=yaw;
    if(simulate_person && person_in_range){*(int *)(memory+S_current_person)=123;*(int *)(memory+0x26884)=1024;}
    if(simulate_door) {
        State *s=(State *)(memory+0x196600-0x45);
        s->door_target=(int)door_entity;
        *(int *)(memory+S_inside)=*(int *)(memory+S_inside)?0:1024;
        return 4096;
    }
    return 0;}
static void advance(void) {advances++;}
static int trace(Vec *from,Vec *to,int flags) {
    if((unsigned)flags==FLOOR_FLAGS) {
        if(from->z==to->z) {
            /* Solid wall x<=0: a centre-to-corner ray detects shallow overlap. */
            if(wall_test && (from->x<=0 || to->x<=0)) {
                *(char **)(trace_result+84)=wall_entity;return 1;
            }
            return 0;
        }
        CHECK(from->x==to->x && from->y==to->y && (from->z-to->z==24576 || from->z-to->z==532480));
        if(!floor_test) return 0;
        *(int **)(trace_result+84)=(int *)floor_entity;hit.z=8192;return 8192;
    }
    CHECK(to->x==from->x && to->y==from->y+18432 && to->z==from->z);
    CHECK(flags==1234);return 789;
}
void _start(void) {
    char *base=memory;
    int offsets[]={S_key_f8,S_key_s,S_key_a,S_key_d};
    for(int i=0;i<4;i++)P(offsets[i])=&zero;
    P(S_ent_character)=(int *)entity;P(S_camera)=(int *)&camera_ptr;
    P(S_window_focus)=&focus;P(S_mouse_mode)=&mousemode;P(S_enable_mouse)=&enablemouse;
    P(S_key_equals)=&equals;P(S_key_pgup)=&pgup;P(S_key_pgdn)=&pgdn;
    P(S_key_minusc)=&minus;V(S_go_outside)=(int)light_mode;
    P(S_key_a)=&a;P(S_key_w)=&w;P(S_key_r)=&r;P(S_mouse_left)=&lmb;
    P(S_mickey)=(int *)&mouse;P(S_time_step)=&dt;
    P(0x27368)=(int *)&trace_result_ptr;P(0x2afcc)=&you;P(0x2a630)=(int *)&hit;
    V(0x2ae98)=(int)length;V(S_vec_rotate)=(int)rotate;V(S_c_move)=(int)move;
    V(0x1b0)=(int)interact;V(0x26c)=(int)advance;V(0x267b4)=(int)trace;
    V(S_player_health)=1024;V(S_player_stamina)=102400;
    *(int *)(entity+28)=90*1024;
    w=1024;controller(base,frame_data);
    CHECK(*(int *)(entity+20)==0); /* no backward kick */
    CHECK(*(int *)(entity+28)==90*1024); /* visual facing is preserved */
    /* Fixed-point yaw must stay stable at rest and wrap at 360 degrees,
       preserving fractional angles after even a one-pixel mouse movement. */
    State *look_state=(State *)(base+0x196600-0x45);
    int yaw_cases[]={90*1024,133*1024+317,20,360*1024-20};
    int mouse_cases[]={0,1024,-1024};
    w=0;
    for(int i=0;i<4;i++) for(int j=0;j<3;j++) {
        look_state->yaw=yaw_cases[i];
        *(int *)(entity+28)=yaw_cases[i];
        mouse.x=mouse_cases[j];
        int expected=(yaw_cases[i]-mouse.x*180/1000)%(360*1024);
        if(expected<0)expected+=360*1024;
        controller(base,frame_data);
        CHECK(look_state->yaw==expected);
        CHECK(*(int *)(entity+28)==expected && *(int *)(camera_data+52)==expected);
        mouse.x=0;
        for(int idle=0;idle<3;idle++) {
            controller(base,frame_data);
            CHECK(look_state->yaw==expected && *(int *)(camera_data+52)==expected);
        }
    }
    look_state->yaw=90*1024;*(int *)(entity+28)=90*1024;w=1024;
    mode=1;controller(base,frame_data);CHECK(*(int *)(entity+20)==512);
    mode=2;controller(base,frame_data);CHECK(*(int *)(entity+16)==0); /* perpendicular depenetration */
    a=1024;moves=0;mode=1;controller(base,frame_data);CHECK(moves==2);a=0;
    /* A blocked attempt with no reported entity still probes for dialogue. */
    State *bump_state=(State *)(memory+0x196600-0x45);
    mode=0;w=1024;interactions=0;bump_state->bump_timer=0;
    controller(base,frame_data);CHECK(!bump_state->moved && interactions==1);
    controller(base,frame_data);CHECK(interactions==1); /* throttled while held */
#ifdef ISLES_RUST_FIXTURE
    /* Still moving toward a person must check even during bump cooldown. */
    mode=1;simulate_person=1;person_in_range=0;int probe_count=interactions;controller(base,frame_data);
    CHECK(bump_state->moved && interactions==probe_count+1 && !V(S_current_person));
    person_in_range=1; /* Cross the shorter reach during the existing cooldown. */
    controller(base,frame_data);CHECK(interactions==probe_count+2 && V(S_current_person)==123);
    controller(base,frame_data);CHECK(interactions==probe_count+3 && V(S_current_person)==123);
    simulate_person=0;V(S_current_person)=0;mode=0;
#endif
    w=0;interactions=0;r=1024;controller(base,frame_data);CHECK(interactions==1);
    controller(base,frame_data);CHECK(interactions==1); /* held use does not repeat */
    r=0;controller(base,frame_data);lmb=1024;controller(base,frame_data);CHECK(interactions==2);
    lmb=0;controller(base,frame_data);V(S_current_person)=123;V(S_context_enter)=2048;
    r=1024;controller(base,frame_data);CHECK(advances==1 && interactions==2);
    Vec from={2000,3000,4000},to={0,0,0};
    CHECK(interaction_trace(base,&from,&to,1234,89123)==789 && last_yaw==89123);
    /* Floor tracking accepts floor/ramp geometry, never scenery or NPCs. */
    int height=-1;floor_test=1;
    *(int *)(floor_entity+148)=3*1024;CHECK(floor_height(base,100,200,16000,&height) && height==8192);
    *(int *)(floor_entity+148)=5*1024;CHECK(floor_height(base,100,200,16000,&height));
    *(int *)(floor_entity+148)=6*1024;CHECK(!floor_height(base,100,200,16000,&height));
    floor_test=0;CHECK(!floor_height(base,100,200,16000,&height));
    /* Door passage requires native approval, a local doorway and a floor. */
    State *state=(State *)(base+0x196600-0x45);
    V(0x258)=(int)door_sound;V(0x6d8)=(int)stamina;
    state->door_target=(int)door_entity;state->door_result=4096;
    *(int *)(door_entity+148)=2048;*(int *)(door_entity+152)=1024;
    *(int *)(entity+16)=0;*(int *)(entity+20)=-8192;
    floor_test=1;*(int *)(floor_entity+148)=3*1024;
    CHECK(cross_door(base,state,(int *)entity) && *(int *)(entity+20)==8192);
    CHECK(cross_door(base,state,(int *)entity) && *(int *)(entity+20)==-8192 && door_sounds==2);
    state->door_result=0;CHECK(!cross_door(base,state,(int *)entity) && door_sounds==2);
    state->door_result=4096;*(int *)(door_entity+152)=2048;
    CHECK(!cross_door(base,state,(int *)entity)); /* map-changing door */
    *(int *)(door_entity+152)=0;floor_test=0;
    CHECK(!cross_door(base,state,(int *)entity)); /* unsupported landing */
    /* Lighting changes only on a new gameplay press, never on a held key,
     * while in menus, or when returning with the key still held. */
    r=0;lmb=0;V(S_current_person)=0;V(S_inside)=0;
    minus=1024;controller(base,frame_data);CHECK(V(S_inside)==1024 && light_calls==1);
    controller(base,frame_data);CHECK(light_calls==1);
    minus=0;controller(base,frame_data);minus=1024;controller(base,frame_data);
    CHECK(V(S_inside)==0 && light_calls==2);
    minus=0;controller(base,frame_data);V(S_menu_on)=1024;minus=1024;
    controller(base,frame_data);V(S_menu_on)=0;controller(base,frame_data);CHECK(light_calls==2);
    minus=0;controller(base,frame_data);focus=0;minus=1024;
    controller(base,frame_data);focus=1024;controller(base,frame_data);CHECK(light_calls==2);
    /* Native door lighting rolls back when its landing is rejected; successful
     * entry/exit commits it with the crossing. */
    simulate_door=1;*(int *)(door_entity+152)=1024;V(S_inside)=0;
    floor_test=0;CHECK(!world_interaction(base,state,(int *)entity));CHECK(V(S_inside)==0);
    floor_test=1;CHECK(world_interaction(base,state,(int *)entity));CHECK(V(S_inside)==1024);
    CHECK(world_interaction(base,state,(int *)entity));CHECK(V(S_inside)==0);
    simulate_door=0; /* subsequent collision tests contain walls, not a door */
    /* Prevent the hull from clipping a wall endpoint, including diagonal corners. */
    wall_test=1;
    CHECK(!clear_hull(base,1024,0,8192));CHECK(clear_hull(base,1536,0,8192));
    *(int *)(wall_entity+148)=5120;CHECK(clear_hull(base,1024,0,8192)); /* ramps are support, not walls */
    *(int *)(wall_entity+148)=0;
    *(int *)(entity+16)=512;*(int *)(entity+20)=0;
    CHECK(recover_corner(base,(int *)entity));CHECK(*(int *)(entity+16)>=1536);
    /* A proposed position intersecting the wall is rejected. */
    *(int *)(entity+16)=1536;*(int *)(entity+20)=0;
    a=1024;w=0;mode=3;controller(base,frame_data);
    CHECK(*(int *)(entity+16)==1536);a=0;
    /* Pressing diagonally into x=0 keeps the legal Y slide even when the
     * native move reports success for an X endpoint rejected by clearance. */
    *(int *)(entity+16)=1536;*(int *)(entity+20)=0;
    mode=4;a=1024;w=1024;controller(base,frame_data);
    CHECK(*(int *)(entity+16)==1536 && *(int *)(entity+20)>0);
    int slide_y=*(int *)(entity+20);controller(base,frame_data);
    CHECK(*(int *)(entity+16)==1536 && *(int *)(entity+20)>slide_y);
    a=0;w=0;mode=1;
    /* Equals is edge-triggered and gated. Fly ignores stamina and walls,
     * moves vertically, then falls back to its clear entry point on bad landing. */
    wall_test=0;simulate_door=0;minus=0;r=0;lmb=0;
    controller(base,frame_data);equals=1024;controller(base,frame_data);
    CHECK(FLIGHT->flying);controller(base,frame_data);CHECK(FLIGHT->flying);
    equals=0;controller(base,frame_data);V(S_player_stamina)=0;
    int z=*(int *)(entity+24);pgup=1024;controller(base,frame_data);pgup=0;
    CHECK(*(int *)(entity+24)>z);pgdn=1024;controller(base,frame_data);pgdn=0;
    CHECK(*(int *)(entity+24)==z);
    int old_y=*(int *)(entity+20);w=1024;controller(base,frame_data);w=0;
    CHECK(*(int *)(entity+20)>old_y);
    floor_test=0;equals=1024;controller(base,frame_data);
    CHECK(!FLIGHT->flying && *(int *)(entity+24)==FLIGHT->z);
    equals=0;controller(base,frame_data);V(S_menu_on)=1024;equals=1024;
    controller(base,frame_data);V(S_menu_on)=0;controller(base,frame_data);CHECK(!FLIGHT->flying);
    equals=0;controller(base,frame_data);equals=1024;controller(base,frame_data);CHECK(FLIGHT->flying);
    /* Valid airborne exit lands on the floor at the current XY. */
    floor_test=1;equals=0;controller(base,frame_data);pgup=1024;
    controller(base,frame_data);pgup=0;equals=1024;controller(base,frame_data);
    CHECK(!FLIGHT->flying && *(int *)(entity+24)==8192);
    /* Focus loss and F8 release suppress the hotkey. */
    equals=0;controller(base,frame_data);focus=0;equals=1024;controller(base,frame_data);
    focus=1024;controller(base,frame_data);CHECK(!FLIGHT->flying);
    equals=0;controller(base,frame_data);state->enabled=0;equals=1024;controller(base,frame_data);
    state->enabled=1;controller(base,frame_data);CHECK(!FLIGHT->flying);
    equals=0;controller(base,frame_data);equals=1024;controller(base,frame_data);CHECK(FLIGHT->flying);
    V(S_level_loading)=1024;controller(base,frame_data);CHECK(!FLIGHT->flying && !FLIGHT->return_valid);
    V(S_level_loading)=0;
#ifdef ISLES_RUNTIME
    /* Turning free movement off clears free-look state before native movement. */
    equals=0;controller(base,frame_data);
    *(int *)(entity+28)=133*1024;state->pitch=37*1024;
    *(int *)(camera_data+56)=state->pitch;state->distance=9000;
    isles_profile()->settings.features&=~ISLES_FREE_MOVEMENT;
    int before_moves=moves;w=1024;mouse.x=2000;
    controller(base,frame_data);
    CHECK(*(int *)(entity+28)==90*1024 && *(int *)(camera_data+52)==90*1024);
    CHECK(!*(int *)(camera_data+56) && !state->active && !state->pitch && !state->distance);
    CHECK(moves==before_moves && mousemode==2048);
    *(int *)(entity+28)=100*1024;controller(base,frame_data);
    CHECK(*(int *)(entity+28)==100*1024); /* native turn remains untouched */
    /* R works in native movement too, once per press and never while unfocused. */
    r=0;controller(base,frame_data);int native_uses=interactions;
    r=1024;controller(base,frame_data);CHECK(interactions==native_uses+1);
    controller(base,frame_data);CHECK(interactions==native_uses+1);
    r=0;controller(base,frame_data);focus=0;r=1024;controller(base,frame_data);
    focus=1024;controller(base,frame_data);CHECK(interactions==native_uses+1);
    r=0;controller(base,frame_data);
    isles_profile()->settings.features|=ISLES_FREE_MOVEMENT;w=0;mouse.x=0;
    controller(base,frame_data);CHECK(state->active && !state->pitch);
#endif
    /* Entity replacement/load clears flight and its return location. */
    /* Safe during load when no character exists. */
    P(S_ent_character)=0;controller(base,frame_data);CHECK(!FLIGHT->flying && !FLIGHT->return_valid);
    __asm__ volatile("int $0x80" : : "a"(1),"b"(fail));__builtin_unreachable();
}
