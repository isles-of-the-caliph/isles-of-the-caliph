#include <assert.h>
#include <string.h>
#include "profile_codec.h"
int main(void){
    IslesProfile p,out,sentinel;unsigned char bytes[ISLES_PROFILE_BYTES];
    isles_defaults(&p,0x12345678,0xaabbccdd);assert(!(p.settings.features&128));
#ifdef ISLES_RUST_FIXTURE
    p.settings.features|=128;
#endif
    p.penalty_ms=123456;isles_defeat(&p,127,1);
    assert(isles_encode(&p,bytes));assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));

#ifdef ISLES_RUST_FIXTURE
    assert(out.settings.features&128);
#endif
    assert(out.penalty_ms==123456 && isles_can_spawn(&out,127));assert(!out.completed);
    assert(!isles_decode(&out,bytes,sizeof bytes,9,8));
    for(unsigned n=0;n<sizeof bytes;n++)assert(!isles_decode(&out,bytes,n,p.profile_id_lo,p.profile_id_hi));
    assert(out.settings.flight_key==0 && out.settings.lighting_key==1);
    sentinel=out;
    for(unsigned i=0;i<sizeof bytes;i++){
        bytes[i]^=1;assert(!isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));
        assert(!memcmp(&out,&sentinel,sizeof out));bytes[i]^=1;
    }
    isles_complete(&p);isles_set_god(&p,1);assert(isles_encode(&p,bytes));
    assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));assert(out.god_mode && !out.penalty_ms);
    p.settings.flight_key=2;p.settings.lighting_key=3;
    assert(isles_encode(&p,bytes));assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));
    assert(out.settings.flight_key==2 && out.settings.lighting_key==3);
    /* Schema 1 reserved words migrate to default shortcuts, preserving progress. */
    bytes[4]=1;memset(bytes+68,0,12);
    unsigned h=2166136261u;for(int i=0;i<80;i++)h=(h^bytes[i])*16777619u;
    for(int i=0;i<4;i++)bytes[80+i]=(unsigned char)(h>>(i*8));
    assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));
    assert(out.schema==ISLES_SCHEMA && out.settings.flight_key==0 && out.settings.lighting_key==1);
    assert(out.completed && out.god_mode && isles_can_spawn(&out,127));
    p.settings.features&=~ISLES_FREE_MOVEMENT;
    assert(isles_encode(&p,bytes));assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));
    assert(!(out.settings.features&(ISLES_FREE_MOVEMENT|ISLES_MOUSE_LOOK)));
    p.settings.features|=ISLES_FREE_MOVEMENT;p.settings.features&=~ISLES_MOUSE_LOOK;
    assert(isles_encode(&p,bytes));assert(isles_decode(&out,bytes,sizeof bytes,p.profile_id_lo,p.profile_id_hi));
    assert((out.settings.features&3)==3);
    return 0;
}
