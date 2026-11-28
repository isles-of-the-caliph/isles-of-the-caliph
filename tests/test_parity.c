/* Cross-language behavior oracle: same inputs, exact state and save bytes. */
#include <assert.h>
#include <string.h>
#include "mod_rules.h"
#include "mod_menu.h"
#include "native_actions.h"
#include "profile_codec.h"
void reference_isles_defaults(IslesProfile *,unsigned,unsigned);
void reference_isles_tick(IslesProfile *,unsigned,IslesActivity);
void reference_isles_defeat(IslesProfile *,int,int);
int reference_isles_boost_native(IslesProfile *,int *,int,enum IslesBoost,int);
int reference_isles_encode(const IslesProfile *,unsigned char *);
int reference_isles_decode(IslesProfile *,const unsigned char *,unsigned,unsigned,unsigned);
int reference_isles_clock_minutes(int,int);
int reference_isles_clock_phase_minutes(int,int *,int *);
IslesRequest reference_isles_menu_activate(IslesMenu *,IslesProfile *,IslesResources *,int);
int reference_isles_menu_slider(IslesMenu *,IslesProfile *,int);
static unsigned seed=0x49534c32;
static unsigned next(void){seed=seed*1664525u+1013904223u;return seed;}
int main(void){
 for(int trial=0;trial<2000;trial++){
  IslesProfile rust,reference,decoded_r,decoded_c;
  unsigned lo=next()|1,hi=next();
  isles_defaults(&rust,lo,hi);reference_isles_defaults(&reference,lo,hi);
  assert(!memcmp(&rust,&reference,sizeof rust));
  int enemy=next()%132-2,credit=next()%2;
  isles_defeat(&rust,enemy,credit);reference_isles_defeat(&reference,enemy,credit);
  int value=next()%104000,old=value,kind=next()%4,alive=next()%2;
  assert(isles_boost_native(&rust,&value,102400,kind,alive)==reference_isles_boost_native(&reference,&old,102400,kind,alive));
  assert(value==old);
  IslesActivity activity={1,1,(int)(next()%2),(int)(next()%2),0,0};
  unsigned elapsed=next()%120000;
  isles_tick(&rust,elapsed,activity);reference_isles_tick(&reference,elapsed,activity);
  IslesMenu mr={.open=1,.page=next()%4,.row=next()%11,.enemy_type=next()%15,.clock_hour=next()%24,.clock_minute=next()%60,.movement_enabled=1},mc=mr;
  /* The new flora row has explicit tests; compare legacy rows with the frozen oracle. */
  if(mr.page==ISLES_WORLD && mr.row==5)mr.row=mc.row=6;
  IslesResources rr={99,100,99,100,100},rc=rr;int direction=(next()%2)?1:-1;
  IslesRequest qr=isles_menu_activate(&mr,&rust,&rr,direction),qc=reference_isles_menu_activate(&mc,&reference,&rc,direction);
  assert(qr.kind==qc.kind && qr.value==qc.value);
  int x=(int)(next()%1000)-100;
  assert(isles_menu_slider(&mr,&rust,x)==reference_isles_menu_slider(&mc,&reference,x));
  assert(!memcmp(&mr,&mc,sizeof mr) && !memcmp(&rr,&rc,sizeof rr));
  assert(!memcmp(&rust,&reference,sizeof rust));
  unsigned char rb[84],cb[84];int re=isles_encode(&rust,rb),ce=reference_isles_encode(&reference,cb);
  assert(re==ce && re && !memcmp(rb,cb,84));
  assert(isles_decode(&decoded_r,rb,84,lo,hi)==reference_isles_decode(&decoded_c,cb,84,lo,hi));
  assert(!memcmp(&decoded_r,&decoded_c,sizeof decoded_r));
  int height=(int)(next()%600000)-300000,dir=(next()%2)?1024:-1024;
  assert(isles_clock_minutes(height,dir)==reference_isles_clock_minutes(height,dir));
  int minute=(int)(next()%1500)-30,rh=42,ch=42,rd=17,cd=17;
  assert(isles_clock_phase_minutes(minute,&rh,&rd)==reference_isles_clock_phase_minutes(minute,&ch,&cd));
  assert(rh==ch && rd==cd);
 }
 return 0;
}
