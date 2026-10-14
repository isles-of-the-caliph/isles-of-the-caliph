#include "symbols.h"
#ifdef ISLES_RUNTIME
#include "runtime.h"
#include "shortcuts.h"
#endif

/* Freestanding i386 code. All engine access is relative to its script data.
 * Acknex var is a signed 22.10 fixed point value, not a C float. */
typedef int var;
typedef struct { var x,y,z; } Vec;
/* The shared enemy AI formerly required abs(dx)<1 OR abs(dy)<1 before
 * beginning an attack. Free-moving players rarely occupy those grid lanes.
 * Keep its 17-unit engagement limit, using horizontal distance instead. */
int enemy_melee_range(int dx,int dy) {
    if(dx<=-17408 || dx>=17408 || dy<=-17408 || dy>=17408)return 0;
    return (long long)dx*dx+(long long)dy*dy < 17408LL*17408;
}
typedef struct {
    int magic, enabled, f8, active, pitch, yaw, entity;
    int light_down, dx, dy, moved, forward, strafe, collision, hitx, hity, hitz;
    int distance;
    int left,right,mx,my,focused,clipped,click,back,ui_context;
    int use_down,bump_timer,door_result,door_target,frame;
} State;
#define V(o) (*(int *)(base+(o)))
#define P(o) (*(int **)(base+(o)))
#define E(o) (*(int *)((char *)ent+(o)))
#define C(o) (*(int *)((char *)cam+(o)))
static __inline__ int key(char *base, int off) { return **(int **)(base+off)!=0; }
static __inline__ int panel(char *base, int off) {
    int *p=*(int **)(base+off); return p && (*(int *)((char *)p+28)&16384);
}

#include "menu_mouse.h"

/* Use the same FLAG2 exclusion as the native player trace. Invisible group-3
 * blockers are for other actors; colliding with them traps the free controller. */
#define WALK_FLAGS ((262156u|0x80000u|0x200000u)<<10)
#define FLOOR_FLAGS ((1u|4u|8u|0x80000u|0x200000u)<<10)

typedef struct {
    int magic,entity,down,flying,return_valid,x,y,z;
} Flight;
#define FLIGHT ((Flight *)(base+0x196690-0x45))

/* c_move can stop with its hull slightly embedded at a polygon endpoint.
 * Check a small clearance margin around the actual hull before accepting it.
 * Rays originate at the player's centre, so an escape cannot cross a wall. */
static int clear_ray(char *base,Vec from,Vec to) {
    int distance=((int (*)(Vec *,Vec *,int))V(0x267b4))(&from,&to,FLOOR_FLAGS);
    if(distance<=0)return 1;
    char *hit=*(char **)P(0x27368);
    char *surface=hit?*(char **)(hit+84):0;
    /* A rising floor can touch the lower clearance rays. Floor tracking and
     * c_move handle it; treating it as a wall would reject walkable ramps. */
    int type=surface?*(int *)(surface+148):0;
    return type==3072 || type==5120;
}
static int clear_hull(char *base,int x,int y,int z) {
    for(int h=1024;h<=7168;h+=3072) {
        Vec from={x,y,z+h};
        for(int i=0;i<8;i++) {
            int dx=i<2 ? (i?1280:-1280) : i<4 ? 0 : (i&1)?1280:-1280;
            int dy=i<2 ? 0 : i<4 ? (i==3?1280:-1280) : (i&2)?1280:-1280;
            Vec to={x+dx,y+dy,z+h};
            if(!clear_ray(base,from,to)) return 0;
        }
    }
    return 1;
}

/* Follow actual floor polygons, including the 8-unit ramps used by the grid
 * game. Only floor/slope entities qualify: NPCs and scenery are not steps. */
static int floor_height(char *base,int x,int y,int z,int *height) {
    Vec from={x,y,z+8192},to={x,y,z-16384};
    int distance=((int (*)(Vec *,Vec *,int))V(0x267b4))(&from,&to,FLOOR_FLAGS);
    char *result=*(char **)P(0x27368);
    int *surface=result ? *(int **)(result+84) : 0;
    if(distance<=0 || !surface) return 0;
    int type=*(int *)((char *)surface+148);
    if(type!=3*1024 && type!=5*1024) return 0;
    Vec *target=(Vec *)P(0x2a630);
    *height=target->z;
    return 1;
}

/* Repair shallow overlaps from old saves or native scripted placement. Search
 * only two units, require a floor, and never cross a blocking surface. */
static int recover_corner(char *base,int *ent) {
    if(clear_hull(base,E(16),E(20),E(24))) return 1;
    for(int radius=512;radius<=2048;radius+=512) {
        for(int i=0;i<8;i++) {
            int dx=i<2 ? (i?radius:-radius) : i<4 ? 0 : (i&1)?radius:-radius;
            int dy=i<2 ? 0 : i<4 ? (i==3?radius:-radius) : (i&2)?radius:-radius;
            int x=E(16)+dx,y=E(20)+dy,z=E(24);
            Vec from={E(16),E(20),E(24)+4096},to={x,y,z+4096};
            if(clear_ray(base,from,to) && floor_height(base,x,y,z,&z)
               && clear_hull(base,x,y,z)) { E(16)=x;E(20)=y;E(24)=z;return 1; }
        }
    }
    return 0;
}

/* Commit each world-axis sweep separately. A rejected wall-facing sweep
 * must not erase a valid tangential sweep from the same diagonal input. */
static void walk_axis(char *base,int *ent,Vec axis,int *collision) {
    if(!axis.x && !axis.y)return;
    int x=E(16),y=E(20),z=E(24),ground;
    if(floor_height(base,x+axis.x,y+axis.y,z,&ground))E(24)=ground;
    /* The hull reaches a stair riser before its centre reaches the tread.
     * Sample the leading hull edge so a valid step can lift the sweep over it.
     * Only native floor/stair support qualifies, within the usual 8-unit rise. */
    int lead_x=x+axis.x+(axis.x>0?1280:axis.x<0?-1280:0);
    int lead_y=y+axis.y+(axis.y>0?1280:axis.y<0?-1280:0);
    if(floor_height(base,lead_x,lead_y,z,&ground) && ground>E(24)
       && ground-z<=8192 && clear_hull(base,x,y,ground)) {
        Vec head={x,y,z+7168},raised={x,y,ground+7168};
        if(clear_ray(base,head,raised))E(24)=ground;
    }
    ((int (*)(void *,Vec *,Vec *,int))V(S_c_move))(ent,(Vec *)0,&axis,WALK_FLAGS);
    int hit=**(int **)(base+0x2afcc);
    if(hit)*collision=hit;
    long long progress=(long long)(E(16)-x)*axis.x+(long long)(E(20)-y)*axis.y;
    if(progress>0 && floor_height(base,E(16),E(20),z,&ground))E(24)=ground;
    if(progress<=0 || !clear_hull(base,E(16),E(20),E(24))) {
        E(16)=x;E(20)=y;E(24)=z;
    }
}

static void toggle_flight(char *base,int *ent) {
    Flight *f=FLIGHT;
    if(!f->flying) {
        f->return_valid=clear_hull(base,E(16),E(20),E(24));
        f->x=E(16);f->y=E(20);f->z=E(24);f->flying=1;
        return;
    }
    /* A long downward trace allows landing after gaining altitude. */
    Vec from={E(16),E(20),E(24)+8192},to={E(16),E(20),E(24)-524288};
    int distance=((int (*)(Vec *,Vec *,int))V(0x267b4))(&from,&to,FLOOR_FLAGS);
    char *hit=*(char **)P(0x27368);
    char *surface=hit?*(char **)(hit+84):0;
    int ground=((Vec *)P(0x2a630))->z;
    if(distance>0 && surface && (*(int *)(surface+148)==3072 || *(int *)(surface+148)==5120)
       && clear_hull(base,E(16),E(20),ground)) {
        E(24)=ground;f->flying=0;
    } else if(f->return_valid && clear_hull(base,f->x,f->y,f->z)) {
        E(16)=f->x;E(20)=f->y;E(24)=f->z;f->flying=0;
    }
    V(S_checking_light)=1024;
}

/* Native collision_checker returns 4 for a permitted local doorway. Its
 * lighting transition used to be followed by move_me's 16-unit grid step.
 * Complete that crossing at the door's plane without bypassing lock checks. */
static int cross_door(char *base,State *s,int *ent) {
    char *door=(char *)s->door_target;
    if(P(S_ent_character)!=ent || V(S_level_loading) || s->door_result!=4096
       || !door || *(int *)(door+148)!=2048
       || (*(int *)(door+152)!=0 && *(int *)(door+152)!=1024)) return 0;
    Vec normal={1024,0,0},angle={*(int *)(door+28),0,0};
    ((void (*)(Vec *,Vec *))V(S_vec_rotate))(&normal,&angle);
    int x=*(int *)(door+16),y=*(int *)(door+20);
    int side=((long long)(E(16)-x)*normal.x+(long long)(E(20)-y)*normal.y)/1024;
    int across=side<0 ? 8192 : -8192;
    int next_x=E(16)+(across-side)*normal.x/1024;
    int next_y=E(20)+(across-side)*normal.y/1024;
    int ground=E(24);
    if(!floor_height(base,next_x,next_y,E(24),&ground)
       || !clear_hull(base,next_x,next_y,ground)) return 0;
    E(16)=next_x;E(20)=next_y;E(24)=ground;
    ((void (*)(void))V(0x258))(); /* native door sound */
    ((void (*)(int))V(0x6d8))(V(S_move_loss));
    V(S_checking_light)=1024;V(S_remove_jinn)=1024;
    return 1;
}

/* Apply the native sky/fog/view transition as well as the inside flag. */
static void lighting(char *base,int inside) {
    ((void (*)(int))V(S_go_outside))(inside+1024);
    V(S_checking_light)=1024;
}

static int world_interaction(char *base,State *s,int *ent) {
    int before=V(S_inside);
    s->door_target=0;
    s->door_result=((int (*)(int,int))V(0x1b0))(s->yaw,0);
    int crossed=cross_door(base,s,ent);
    /* Native lighting changes precede movement. A rejected landing must not
     * leave the mode flipped while the player remains on the same side.
     * A level transition owns its own lighting and must not be rolled back. */
    if(!crossed && P(S_ent_character)==ent && !V(S_level_loading)
       && s->door_result==4096 && s->door_target
       && *(int *)((char *)s->door_target+152)==1024
       && V(S_inside)!=before) lighting(base,before);
    return crossed;
}

void controller(char *base, char *frame) {
    State *s=(State *)(base+0x196600-0x45);
    int *config=(int *)(base+0x196680-0x45);
    int sensitivity=config[0], speed_setting=config[1], invert=config[2];
    if(sensitivity<1 || sensitivity>2000) sensitivity=180;
    if(speed_setting<64 || speed_setting>8192) speed_setting=2048;
    #ifdef ISLES_RUNTIME
    IslesProfile *profile=isles_profile();
    sensitivity=profile->settings.sensitivity_milli;
    speed_setting=isles_speed(profile)*64/1000;
    invert=profile->settings.invert_y;
    int free_move=isles_feature(ISLES_FREE_MOVEMENT);
    int mouse_look=free_move;
    static int native_entity;
#else
    int free_move=1,mouse_look=1;
#endif
    int *ent=P(S_ent_character), *cam=* (int **)P(S_camera);
    init_state(s);
    s->frame=(int)frame;
    Flight *flight=FLIGHT;
    if(flight->magic!=0x464c5931 || flight->entity!=(int)ent) {
        int *p=(int *)flight;for(int i=0;i<8;i++)p[i]=0;
        flight->magic=0x464c5931;flight->entity=(int)ent;
        flight->down=key(base,S_key_equals);
    }
    #ifdef ISLES_RUNTIME
    int equals=key(base,isles_shortcuts[isles_profile()->settings.flight_key].offset);
    #else
    int equals=key(base,S_key_equals);
    #endif
    int fly_press=equals&&!flight->down;flight->down=equals;
    if(V(S_level_loading)) {flight->flying=0;flight->return_valid=0;}
#ifdef ISLES_RUNTIME
    if(!ent || V(S_level_loading))native_entity=0;
#endif

    int f8=key(base,S_key_f8);
    if(f8&&!s->f8) s->enabled=!s->enabled;
    s->f8=f8;
    int active=ent && cam && s->enabled && *P(S_window_focus)
        && !V(S_menu_on) && !V(S_inv_on) && !V(S_map_on)
        && !V(S_level_loading) && V(S_player_health)>0
        && !panel(base,S_quest_pan) && !panel(base,S_config_pan)
        && !panel(base,0x273f4) /* intro_pan */
        && !panel(base,0x2688c) && !panel(base,0x26890); /* controls */
    #ifdef ISLES_RUNTIME
    int light=key(base,isles_shortcuts[isles_profile()->settings.lighting_key].offset);
    #else
    int light=key(base,S_key_minusc);
    #endif
    int light_press=light&&!s->light_down; s->light_down=light;
    if (!active) {
        s->active=0; s->use_down=key(base,S_key_r)||key(base,S_mouse_left)||V(0x2adb4);
        *P(S_mouse_mode)=2048; return;
    }
    #ifdef ISLES_RUNTIME
    fly_press=fly_press && free_move;
#endif
    if(light_press) lighting(base,V(S_inside)?0:1024);
#ifdef ISLES_RUNTIME
    if(!free_move){
        /* Hand native grid movement a cardinal heading and level camera once.
         * Do not continually overwrite its own turn animation afterwards. */
        if(native_entity!=(int)ent){
            int yaw=E(28)%(360*1024);if(yaw<0)yaw+=360*1024;
            if(!V(S_player_on_boat))E(28)=((yaw+45*1024)/(90*1024)%4)*90*1024;
            C(52)=E(28);C(56)=0;C(60)=0;
            native_entity=(int)ent;
        }
        s->active=0;s->pitch=0;s->yaw=E(28);s->distance=0;
        s->dx=s->dy=s->forward=s->strafe=s->moved=s->collision=0;
        s->bump_timer=0;s->use_down=key(base,S_key_r)||key(base,S_mouse_left)||V(0x2adb4);
        *P(S_mouse_mode)=2048;
        return;
    }
    native_entity=0;
#endif
    *P(S_enable_mouse)=1024;
    *P(S_mouse_mode)=0;
    if (!s->active || s->entity!=(int)ent) {
        s->yaw=E(28);
        if(s->entity!=(int)ent) { s->pitch=0; s->distance=0; }
        s->entity=(int)ent; s->active=1;
    } else if(mouse_look) {
        Vec *mouse=(Vec *)P(S_mickey);
        s->dx=mouse->x; s->dy=mouse->y;
        /* Mouse deltas already describe displacement this frame. */
        if(mouse->x<1024000 && mouse->x>-1024000) s->yaw-=mouse->x*sensitivity/1000;
        if(mouse->y<1024000 && mouse->y>-1024000)
            s->pitch+=(invert==1?1:-1)*(mouse->y*sensitivity/1000);
        s->yaw%=360*1024; if(s->yaw<0)s->yaw+=360*1024;
        int limit=80;
#ifdef ISLES_RUNTIME
        limit=profile->settings.pitch_limit;
#endif
        if(s->pitch>limit*1024)s->pitch=limit*1024;
        if(s->pitch< -limit*1024)s->pitch= -limit*1024;
    }
    if(!mouse_look){
        s->yaw=E(28);s->pitch=0;
#ifdef ISLES_RUNTIME
        if(free_move && !V(S_player_on_boat)){
            int dt=*P(S_time_step);if(dt<0)dt=0;if(dt>1024)dt=1024;
            s->yaw+=(key(base,0x27de8)-key(base,0x27d2c))*dt*90/16;
            s->yaw%=360*1024;if(s->yaw<0)s->yaw+=360*1024;
        }
#endif
    }
    if(!V(S_player_on_boat) && (free_move || mouse_look)) E(28)=s->yaw;
    if(!free_move){
        /* Native grid movement accepts cardinal headings only. Camera look
         * can remain continuous while movement uses its nearest heading. */
        if(mouse_look && !V(S_player_on_boat))E(28)=((s->yaw+45*1024)/(90*1024)%4)*90*1024;
        if(mouse_look){C(52)=s->yaw;C(56)=s->pitch;C(60)=0;}
        return;
    }
    /* Keep a small, fixed world-aligned collision footprint. Rotating a box
     * against fence corners can expand it into both faces and trap c_move. */
    E(104)=-1024; E(108)=-1024; E(112)=1024;
    E(116)=1024; E(120)=1024; E(124)=7168;
    if(fly_press && !V(S_player_on_boat)) toggle_flight(base,ent);
    int forward=key(base,S_key_w)-key(base,S_key_s);
    int strafe=key(base,S_key_a)-key(base,S_key_d);
    s->forward=forward; s->strafe=strafe; s->moved=0; s->collision=0;
    if(flight->flying && !V(S_player_on_boat)) {
        int dt=*P(S_time_step);if(dt>1024)dt=1024;if(dt<0)dt=0;
        int speed=dt*speed_setting/1024;
        int up=key(base,S_key_pgup)-key(base,S_key_pgdn);
        int count=(forward!=0)+(strafe!=0)+(up!=0);
        if(count==2)speed=speed*724/1024;else if(count==3)speed=speed*591/1024;
        Vec move={forward*speed,strafe*speed,0},angle={s->yaw,s->pitch,0};
        ((void (*)(Vec *,Vec *))V(S_vec_rotate))(&move,&angle);
        E(16)+=move.x;E(20)+=move.y;E(24)+=move.z+up*speed;
        if(count) {*(int *)(frame+0x18)=1024;V(S_checking_light)=1024;}
    } else if ((forward||strafe) && !V(S_player_on_boat) && (V(S_player_stamina)>=5*1024
#ifdef ISLES_RUNTIME
        || (profile->god_mode && profile->completed)
#endif
        )) {
        recover_corner(base,ent);
        int dt=*P(S_time_step); if(dt>1024)dt=1024; if(dt<0)dt=0;
        int speed=dt*speed_setting/1024; if(forward&&strafe)speed=speed*724/1024;
        Vec rel={forward*speed,strafe*speed,0};
        Vec intended=rel, angle={s->yaw,0,0};
        ((void (*)(Vec *,Vec *))V(S_vec_rotate))(&intended,&angle);
        int before_x=E(16),before_y=E(20);
        int facing=E(28); E(28)=0;
        Vec axis={intended.x,0,0};
        walk_axis(base,ent,axis,&s->collision);
        axis.x=0;axis.y=intended.y;
        walk_axis(base,ent,axis,&s->collision);
        E(28)=facing;
        Vec actual={E(16)-before_x,E(20)-before_y,0};
        int distance=((int (*)(Vec *))V(0x2ae98))(&actual);
        s->moved=distance;
        if(distance>0) {
            s->distance+=distance;
            if(s->distance>=16384) {
                s->distance-=16384;
                ((void (*)(int))V(0x6d8))(V(S_move_loss)); /* reduce_stamina */
                ((void (*)(void *))V(0x1c4))(ent); /* cover_check */
            }
            *(int *)(frame+0x18)=1024;
            V(S_checking_light)=1024; V(S_remove_jinn)=1024;
            V(S_current_person)=0; V(S_context_enter)=0;
            V(S_context_approve)=0; V(S_mytreasure)=0;
            int *p=P(S_dialogue_pan); if(p) *(int *)((char *)p+28)&=~16384;
            p=P(S_dialogue_txt); if(p) *(int *)((char *)p+28)&=~16384;
        }
    }
    int use=key(base,S_key_r)||key(base,S_mouse_left)||V(0x2adb4);
    int press=use&&!s->use_down; s->use_down=use;
    if(s->bump_timer>0) s->bump_timer-=*P(S_time_step);
    /* c_move and our clearance rollback can stop motion without setting you.
     * A stalled forward attempt must still run the normal interaction trace. */
    int bump=forward>0 && (V(S_player_stamina)>=5*1024
#ifdef ISLES_RUNTIME
        || (profile->god_mode && profile->completed)
#endif
        )
        && (s->collision || !s->moved) && !V(S_current_person) && s->bump_timer<=0;
    if(!flight->flying && !V(S_player_on_boat) && (press || bump)) {
        if(press && V(S_current_person) && V(S_context_enter)) {
            ((void (*)(void))V(0x26c))(); /* enter_context: advance native dialogue */
        } else if(!V(S_current_person)) {
            if(world_interaction(base,s,ent)) *(int *)(frame+0x18)=1024;
        }
        s->bump_timer=5*1024;
    }
    if(!V(S_player_on_boat)) {
        C(40)=E(16); C(44)=E(20); C(48)=E(24)+8192;
        *(int *)(frame+0x20)=E(16); *(int *)(frame+0x24)=E(20);
        *(int *)(frame+0x28)=E(24)+8192;
    }
    
    C(52)=s->yaw; C(56)=s->pitch; C(60)=0;
}

/* Extend the game's own input readers, retaining their debounce and action logic.
 * Arrows are aliases for its navigation readers; on-foot movement remains WASD.
 * Mouse buttons act only while the gameplay mouse is captured. */
int rebind(char *base, int original, int kind) {
    if(kind==6) ui_mouse(base);
#ifdef ISLES_RUNTIME
    if(isles_menu_visible())return 0;
#endif
    if (!key(base,S_window_focus)) return original;
    State *ui=(State *)(base+0x196600-0x45);
    if(kind==6) return original || ui->click ? 1024 : 0;
    if(kind==7) return original || ui->back ? 1024 : 0;
    if (kind==2) return original || key(base,S_key_cuu) ? 1024 : 0;
    if (kind==3) return original || key(base,S_key_cud) ? 1024 : 0;
    if (kind==4) return original || key(base,S_key_cul) ? 1024 : 0;
    if (kind==5) return original || key(base,S_key_cur) ? 1024 : 0;
    State *s=(State *)(base+0x196600-0x45);
    int captured=s->magic==0x43414c4d && s->enabled && s->active
        && !V(S_menu_on) && !V(S_inv_on) && !V(S_map_on)
        && !V(S_level_loading) && V(S_player_health)>0
        && !panel(base,S_quest_pan) && !panel(base,S_config_pan)
        && !panel(base,0x273f4) && !panel(base,0x2688c) && !panel(base,0x26890);
    int pressed=original;
    if (kind==0) pressed |= key(base,S_key_r) || (captured && key(base,S_mouse_left));
    if (kind==1) pressed |= key(base,S_key_space) || (captured && key(base,S_mouse_right));
    return pressed ? 1024 : 0;
}

/* Extend the original cardinal-only interaction trace to the current yaw.
 * Keep its native hit dispatch for NPC dialogue, doors, switches and pickups. */
int interaction_trace(char *base,Vec *from,Vec *to,int flags,int yaw) {
    Vec direction={18*1024,0,0}, angle={yaw,0,0};
    ((void (*)(Vec *,Vec *))V(S_vec_rotate))(&direction,&angle);
    to->x=from->x+direction.x;to->y=from->y+direction.y;to->z=from->z;
    int distance=((int (*)(Vec *,Vec *,int))V(0x267b4))(from,to,flags);
    char *hit=*(char **)P(0x27368);
    char *door=hit ? *(char **)(hit+84) : 0;
    if(door && *(int *)(door+148)==2048)
        ((State *)(base+0x196600-0x45))->door_target=(int)door;
    return distance;
}

/* Dialogue sprites and signs were selected with a zero-width ray designed for
 * grid-centred approaches. Retry a small, symmetric aim cone for these native
 * dialogue types only. Every candidate still needs an unobstructed engine ray.
 * Combat and automatic door traversal continue using the exact original ray. */
static int dialogue_target(char *entity) {
    if(!entity)return 0;
    int type=*(int *)(entity+148)/1024;
    return type==6 || type==7 || type==9 || type==21 || type==24
        || type==41 || type==42 || type==66 || type==70 || type==77
        || type==79 || type==84 || type==85 || type==86;
}
int use_trace(char *base,Vec *from,Vec *to,int flags,int yaw) {
    int distance=interaction_trace(base,from,to,flags,yaw);
    char *hit=*(char **)P(0x27368);
    char *entity=hit ? *(char **)(hit+84) : 0;
    if(dialogue_target(entity))return distance;
    /* Never divert a centre hit on a door, enemy, item or switch. */
    int type=entity ? *(int *)(entity+148)/1024 : 0;
    if(entity && type!=0 && type!=1 && type!=3 && type!=5 && type!=33)
        return distance;
    for(int step=1;step<=6;step++) {
        int offset=((step+1)/2)*5*1024;
        if(step&1)offset=-offset;
        distance=interaction_trace(base,from,to,flags,yaw+offset);
        hit=*(char **)P(0x27368);
        entity=hit ? *(char **)(hit+84) : 0;
        if(dialogue_target(entity))return distance;
    }
    /* Restore all engine trace outputs, not just hit.entity, on a miss. */
    return interaction_trace(base,from,to,flags,yaw);
}
