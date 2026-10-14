#ifndef ISLES_REPEAT_H
#define ISLES_REPEAT_H
/* Delay/interval autorepeat, with a bounded linear interval ramp.
 * Model: https://doc.qt.io/qt-6/qabstractbutton.html#autoRepeat-prop
 * Acceleration: https://doc.qt.io/qt-6/qabstractspinbox.html#accelerated-prop
 * Use monotonic elapsed time; never issue catch-up bursts after stalls. */
typedef struct {unsigned last,interval;int active,target;} IslesRepeat;
static int isles_repeat_poll(IslesRepeat *r,unsigned now,int held,int pressed,int target,int eligible){
    if(!eligible || !held){r->active=0;return 0;}
    if(pressed){r->active=1;r->target=target;r->last=now;r->interval=1000;return 0;}
    if(!r->active)return 0;
    if(r->target!=target){r->active=0;return 0;}
    if(now-r->last<r->interval)return 0;
    r->last=now;
    if(r->interval>500)r->interval-=100;
    return 1;
}
#endif
