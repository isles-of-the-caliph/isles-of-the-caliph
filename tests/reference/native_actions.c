#include "native_actions.h"
int isles_boost_native(IslesProfile *p,int *value,int maximum,enum IslesBoost kind,int alive){
    if(!alive || !isles_valid(p) || p->god_mode || kind<ISLES_HP || kind>ISLES_SILVER)return 0;
    int limit=kind==ISLES_SILVER?2147483647:maximum;
    if(*value<0 || *value>=limit)return 0;
    int increment=limit-*value<1024?limit-*value:1024;
    if(kind==ISLES_SILVER && increment!=1024)return 0;
    *value+=increment;
    p->penalty_ms=p->penalty_ms>ISLES_PENALTY_MAX-ISLES_PENALTY_STEP
        ?ISLES_PENALTY_MAX:p->penalty_ms+ISLES_PENALTY_STEP;
    return 1;
}
/* Verified 1.3.4 state: combined poison/disease IDs, hunger/fatigue fractions,
 * and the pending poison/disease damage channels. Native universal cure resets
 * maximum and current stamina to 100 (script 0x5f421..0x5f4cf). */
int isles_cleanse_native(IslesProfile *p,char *base){
    if(!isles_valid(p) || *(int *)(base+0x28680)<=0)return 0;
    static const int ailments[]={0x28694,0x28678,0x28684,0x286a4,0x269c4,0x269b8};
    int changed=0;
    for(unsigned i=0;i<sizeof(ailments)/sizeof(ailments[0]);i++)
        if(*(int *)(base+ailments[i]))changed=1;
    if(*(int *)(base+0x27ff0)<102400 || *(int *)(base+0x2869c)<102400)changed=1;
    /* These accumulated ailment values also drive recovery limits and HUD
     * windows. Clear even on a healthy no-op to repair earlier cleanses. */
    static const int caches[]={0x269a4,0x269a8,0x269ac,0x26994,0x26998,0x2699c,0x269a0,0x286b8,0x26a9c};
    int repaired=0;
    for(unsigned i=0;i<sizeof(caches)/sizeof(caches[0]);i++){
        int *value=(int *)(base+caches[i]);
        if(*value)repaired=1;
        *value=0;
    }
    /* 59 is the transparent half of each 118px overlay, not zero.
     * Full stamina gives (100+50)/100 = 1.5 in the native update loop. */
    static const int derived[]={0x286bc,0x26aa0,0x29430,0x29428};
    for(unsigned i=0;i<4;i++){
        int *value=(int *)(base+derived[i]),expected=i==3?1536:59*1024;
        if(*value!=expected)repaired=1;
        *value=expected;
    }
    if(!changed)return repaired?2:0;
    for(unsigned i=0;i<sizeof(ailments)/sizeof(ailments[0]);i++)*(int *)(base+ailments[i])=0;
    *(int *)(base+0x27ff0)=102400;
    *(int *)(base+0x2869c)=102400;
    if(!p->god_mode)p->penalty_ms=p->penalty_ms>ISLES_PENALTY_MAX-ISLES_PENALTY_STEP
        ?ISLES_PENALTY_MAX:p->penalty_ms+ISLES_PENALTY_STEP;
    return 1;
}
int isles_clock_minutes(int height,int direction){
    if(height< -204800)height=-204800;
    if(height>204800)height=204800;
    int phase=direction>0?height+204800:204800-height;
    int minutes=(phase*18+5120)/10240;
    if(minutes>=720)minutes=719;
    return minutes+(direction>0?0:720);
}
int isles_clock_phase_minutes(int minutes,int *height,int *direction){
    if(minutes<0 || minutes>=1440)return 0;
    int phase=(minutes%720)*10240/18;
    *direction=minutes<720?1024:-1024;
    *height=minutes<720?phase-204800:204800-phase;
    if(*height<=-204800)*height=-204799;
    if(*height>=204800)*height=204799;
    return 1;
}
int isles_clock_phase(int hour,int *height,int *direction){
    return hour>=0 && hour<24 && isles_clock_phase_minutes(hour*60,height,direction);
}
