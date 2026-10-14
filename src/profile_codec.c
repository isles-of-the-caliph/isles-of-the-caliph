#include "profile_codec.h"
static void put(unsigned char *p,IslesU32 v){for(int i=0;i<4;i++)p[i]=(unsigned char)(v>>(8*i));}
static IslesU32 get(const unsigned char *p){IslesU32 v=0;for(int i=0;i<4;i++)v|=(IslesU32)p[i]<<(8*i);return v;}
static IslesU32 checksum(const unsigned char *p,unsigned n){IslesU32 h=2166136261u;while(n--)h=(h^*p++)*16777619u;return h;}
int isles_encode(const IslesProfile *p,unsigned char out[ISLES_PROFILE_BYTES]){
    if(!isles_valid(p))return 0;
    for(unsigned i=0;i<ISLES_PROFILE_BYTES;i++)out[i]=0;
    put(out,0x534c5349);put(out+4,p->schema);put(out+8,ISLES_PROFILE_BYTES);
    put(out+12,p->profile_id_lo);put(out+16,p->profile_id_hi);
    put(out+20,p->settings.features);put(out+24,p->settings.sensitivity_milli);
    put(out+28,p->settings.speed_milli);put(out+32,p->settings.invert_y);put(out+36,p->settings.pitch_limit);
    for(int i=0;i<4;i++)put(out+40+i*4,p->defeated[i]);
    put(out+56,p->completed);put(out+60,p->god_mode);put(out+64,p->penalty_ms);
    put(out+68,p->settings.flight_key);put(out+72,p->settings.lighting_key);
    put(out+80,checksum(out,80));return 1;
}
int isles_decode(IslesProfile *p,const unsigned char *in,unsigned size,IslesU32 lo,IslesU32 hi){
    if(size!=ISLES_PROFILE_BYTES || get(in)!=0x534c5349 || (get(in+4)!=1 && get(in+4)!=ISLES_SCHEMA)
       || get(in+8)!=ISLES_PROFILE_BYTES || get(in+12)!=lo || get(in+16)!=hi
       || get(in+80)!=checksum(in,80))return 0;
    for(int i=get(in+4)==1?68:76;i<80;i++)if(in[i])return 0;
    IslesProfile candidate;isles_defaults(&candidate,lo,hi);
    candidate.settings.features=get(in+20)|ISLES_FLIGHT|ISLES_LIGHTING;
    candidate.settings.features&=~ISLES_MOUSE_LOOK;
    if(candidate.settings.features&ISLES_FREE_MOVEMENT)candidate.settings.features|=ISLES_MOUSE_LOOK;
    candidate.settings.sensitivity_milli=(int)get(in+24);
    candidate.settings.speed_milli=(int)get(in+28);candidate.settings.invert_y=(int)get(in+32);
    candidate.settings.pitch_limit=(int)get(in+36);
    for(int i=0;i<4;i++)candidate.defeated[i]=get(in+40+i*4);
    candidate.completed=get(in+56);candidate.god_mode=get(in+60);candidate.penalty_ms=get(in+64);
    if(get(in+4)==2){candidate.settings.flight_key=(int)get(in+68);candidate.settings.lighting_key=(int)get(in+72);}
    if(!isles_valid(&candidate))return 0;
    *p=candidate;return 1;
}
