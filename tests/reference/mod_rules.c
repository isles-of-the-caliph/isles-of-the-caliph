#include "mod_rules.h"
#include "shortcuts.h"
void isles_defaults(IslesProfile *p, IslesU32 lo, IslesU32 hi) {
    unsigned char *b=(unsigned char *)p;
    for(unsigned i=0;i<sizeof(*p);++i)b[i]=0;
    p->schema=ISLES_SCHEMA;p->profile_id_lo=lo;p->profile_id_hi=hi;
    p->settings.features=ISLES_DEFAULT_FEATURES;
    p->settings.sensitivity_milli=180;p->settings.speed_milli=32000;
    p->settings.pitch_limit=80;p->settings.flight_key=0;p->settings.lighting_key=1;
}
int isles_valid(const IslesProfile *p) {
    return p->schema==ISLES_SCHEMA && (p->profile_id_lo || p->profile_id_hi)
        && !(p->settings.features & ~ISLES_DEFAULT_FEATURES)
        && p->settings.sensitivity_milli>=1 && p->settings.sensitivity_milli<=2000
        && p->settings.speed_milli>=1000 && p->settings.speed_milli<=128000
        && (p->settings.invert_y==0 || p->settings.invert_y==1)
        && p->settings.pitch_limit>=0 && p->settings.pitch_limit<=80
        && p->settings.flight_key>=0 && p->settings.flight_key<ISLES_SHORTCUT_COUNT
        && p->settings.lighting_key>=0 && p->settings.lighting_key<ISLES_SHORTCUT_COUNT
        && p->settings.flight_key!=p->settings.lighting_key
        && p->completed<=1 && p->god_mode<=1
        && (!p->god_mode || p->completed)
        && p->penalty_ms<=ISLES_PENALTY_MAX
        && (!p->god_mode || !p->penalty_ms);
}
int isles_active(IslesActivity a) {
    return a.loaded && a.alive && a.focused && !a.menu && !a.loading && !a.dialogue;
}
void isles_tick(IslesProfile *p, IslesU32 elapsed, IslesActivity a) {
    if(p->god_mode && p->completed){p->penalty_ms=0;return;}
    if(!isles_active(a))return;
    p->penalty_ms=elapsed>=p->penalty_ms?0:p->penalty_ms-elapsed;
}
int isles_boost(IslesProfile *p, IslesResources *r, enum IslesBoost kind) {
    if(!isles_valid(p) || r->health<=0 || (p->god_mode && p->completed))return 0;
    if(kind==ISLES_HP){if(r->health>=r->max_health)return 0;++r->health;}
    else if(kind==ISLES_STAMINA){if(r->stamina>=r->max_stamina)return 0;++r->stamina;}
    else if(kind==ISLES_SILVER){if(r->silver<0 || r->silver>=2097151)return 0;++r->silver;}
    else return 0;
    p->penalty_ms=p->penalty_ms>ISLES_PENALTY_MAX-ISLES_PENALTY_STEP
        ?ISLES_PENALTY_MAX:p->penalty_ms+ISLES_PENALTY_STEP;
    return 1;
}
int isles_set_god(IslesProfile *p, int enabled) {
    if(enabled && !p->completed)return 0;
    p->god_mode=!!enabled;
    if(enabled)p->penalty_ms=0;
    return 1;
}
void isles_complete(IslesProfile *p){p->completed=1;}
void isles_defeat(IslesProfile *p,int type,int credit){
    if(credit && type>=0 && type<ISLES_ENEMY_TYPES)
        p->defeated[(unsigned)type/32]|=1u<<((unsigned)type%32);
}
int isles_can_spawn(const IslesProfile *p,int type){
    return type>=0 && type<ISLES_ENEMY_TYPES
        && !!(p->defeated[(unsigned)type/32] & (1u<<((unsigned)type%32)));
}
int isles_penalized(const IslesProfile *p){return p->penalty_ms && !(p->god_mode && p->completed);}
int isles_speed(const IslesProfile *p){return p->settings.speed_milli/(isles_penalized(p)?2:1);}
int isles_timer(const IslesProfile *p,char out[6]){
    if(!isles_penalized(p)){out[0]=0;return 0;}
    unsigned secs=(p->penalty_ms+999)/1000,minutes=secs/60;secs%=60;
    out[0]='0'+minutes/10;out[1]='0'+minutes%10;out[2]=':';
    out[3]='0'+secs/10;out[4]='0'+secs%10;out[5]=0;return 1;
}
int isles_can_spend(const IslesProfile *p,int available,int amount){
    return amount>=0 && ((p->god_mode && p->completed) || available>=amount);
}
int isles_spend(const IslesProfile *p,int available,int amount){
    if(!isles_can_spend(p,available,amount))return available;
    return p->god_mode && p->completed?available:available-amount;
}
int isles_damage(const IslesProfile *p,int health,int amount){
    if(amount<=0 || (p->god_mode && p->completed))return health;
    return amount>=health?0:health-amount;
}
