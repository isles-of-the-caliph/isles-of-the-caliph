#include <assert.h>
#include "repeat.h"
int main(void){
 IslesRepeat r={0};unsigned now=0;
 assert(!isles_repeat_poll(&r,now,1,1,0,1));
 for(int i=0;i<20;i++){
  unsigned interval=i<5?1000-i*100:500;
  assert(!isles_repeat_poll(&r,now+interval-1,1,0,0,1));
  now+=interval;assert(isles_repeat_poll(&r,now,1,0,0,1));
 }
 assert(!isles_repeat_poll(&r,now,0,0,0,1));
 assert(!isles_repeat_poll(&r,now+2000,1,0,0,1));
 assert(!isles_repeat_poll(&r,now,1,1,0,1));
 assert(!isles_repeat_poll(&r,now+2000,1,0,1,1));
 assert(!isles_repeat_poll(&r,now+4000,1,0,1,1));
 assert(!isles_repeat_poll(&r,now,1,1,0,1));
 assert(!isles_repeat_poll(&r,now+2000,1,0,0,0));
 assert(!isles_repeat_poll(&r,now+4000,1,0,0,1));
 assert(!isles_repeat_poll(&r,~0u-500,1,1,0,1));
 assert(isles_repeat_poll(&r,499,1,0,0,1));
 assert(isles_repeat_poll(&r,9999,1,0,0,1));
 assert(!isles_repeat_poll(&r,9999,1,0,0,1));
 return 0;
}
