#include <assert.h>
#include <string.h>
#include "mod_rules.h"
int main(void){
    IslesProfile p;isles_defaults(&p,1,2);assert(isles_valid(&p));
    IslesResources r={90,100,30,100,0};char timer[6];
    IslesActivity active={1,1,1,0,0,0};
    assert(!isles_timer(&p,timer));assert(timer[0]==0);
    assert(!isles_set_god(&p,1));assert(!p.god_mode);
    assert(isles_boost(&p,&r,ISLES_HP));assert(r.health==91);
    assert(isles_speed(&p)==16000);assert(isles_timer(&p,timer));assert(!strcmp(timer,"01:00"));
    isles_tick(&p,1,active);assert(isles_timer(&p,timer));assert(!strcmp(timer,"01:00"));
    isles_tick(&p,1000,active);assert(p.penalty_ms==58999);
    assert(isles_boost(&p,&r,ISLES_STAMINA));assert(r.stamina==31);assert(p.penalty_ms==118999);
    for(int i=0;i<1000;++i)assert(isles_boost(&p,&r,ISLES_SILVER));
    assert(r.silver==1000);assert(p.penalty_ms==900000);assert(isles_valid(&p));
    assert(isles_timer(&p,timer));assert(!strcmp(timer,"15:00"));
    for(int i=0;i<6;i++){
        IslesActivity paused=active;
        switch(i){case 0:paused.loaded=0;break;case 1:paused.alive=0;break;case 2:paused.focused=0;break;case 3:paused.menu=1;break;case 4:paused.loading=1;break;case 5:paused.dialogue=1;break;}
        isles_tick(&p,12345,paused);assert(p.penalty_ms==900000);
    }
    isles_tick(&p,899999,active);assert(isles_timer(&p,timer));assert(!strcmp(timer,"00:01"));
    isles_tick(&p,100,active);assert(!p.penalty_ms);assert(!isles_timer(&p,timer));assert(isles_speed(&p)==32000);
    r.health=100;assert(!isles_boost(&p,&r,ISLES_HP));assert(!p.penalty_ms);
    for(int i=-1;i<=128;i++){
        assert(!isles_can_spawn(&p,i));isles_defeat(&p,i,0);assert(!isles_can_spawn(&p,i));
    }
    isles_defeat(&p,31,1);isles_defeat(&p,127,1);
    assert(isles_can_spawn(&p,31));assert(isles_can_spawn(&p,127));assert(!isles_can_spawn(&p,32));
    isles_boost(&p,&r,ISLES_SILVER);isles_complete(&p);assert(isles_set_god(&p,1));
    assert(!p.penalty_ms);assert(!isles_timer(&p,timer));assert(!isles_can_spawn(&p,32));
    assert(isles_can_spend(&p,0,100));assert(isles_spend(&p,7,100)==7);assert(isles_damage(&p,100,100000)==100);
    assert(!isles_boost(&p,&r,ISLES_SILVER));assert(isles_set_god(&p,0));assert(!p.penalty_ms);
    assert(!isles_can_spend(&p,7,100));assert(isles_spend(&p,100,7)==93);assert(isles_damage(&p,100,100000)==0);
    IslesProfile second;isles_defaults(&second,3,4);assert(!second.completed);assert(!isles_can_spawn(&second,31));
    p.penalty_ms=900001;assert(!isles_valid(&p));p.penalty_ms=0;p.god_mode=1;p.completed=0;assert(!isles_valid(&p));
    return 0;
}
