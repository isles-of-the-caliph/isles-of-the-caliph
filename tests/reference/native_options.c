#include "native_options.h"
#define V(o) (*(int *)(base+(o)))
#define FN(o,ret,args) ((ret (*)args)V(o))
typedef struct {int x,y,z;} OptionsVec;
static int audio_ready,last_game_volume,last_music_volume;
static void tune(char *base,int offset,int level,float gain){
    int handle=V(offset);
    if(!handle || !FN(0x2930c,int,(int))(handle))return;
    int volume=(int)(level*gain);
    /* snd_tune(0) means leave volume unchanged. One fixed-point unit
     * quantizes to silence in the engine mixer, while retaining playback. */
    if(volume<1)volume=1;
    if(volume>100*1024)volume=100*1024;
    FN(0x293c8,int,(int,int,int,int))(handle,volume,0,0);
}
void isles_options_audio(char *base){
    if(!V(0x2930c) || !V(0x293c8))return;
    float game=*(float *)(base+0x27f30),music=*(float *)(base+0x28258);
    if(!audio_ready || last_music_volume!=V(0x28258)){
        tune(base,0x28228,V(0x28254),music);
        last_music_volume=V(0x28258);
    }
    if(!audio_ready || last_game_volume!=V(0x27f30)){
        /* Match the native sound producers' pre-gain levels. Their normal
         * updates are paused in Options, and ambience only sets volume at play. */
        tune(base,0x265a4,50*1024,game);
        tune(base,0x268b8,V(0x268bc),game);
        tune(base,0x26668,V(0x2666c),game);
        tune(base,0x27f60,100*1024-(int)(V(0x27f64)/1.2f),game);
        tune(base,0x2afa8,100*1024-(int)(V(0x2afac)/1.2f),game);
        tune(base,0x282d0,100*1024-(int)(V(0x282d4)/1.2f),game);
        tune(base,0x28f08,(V(0x273e4)?25:100)*1024,game);
        last_game_volume=V(0x27f30);
    }
    audio_ready=1;
}
void isles_options_labels(char *base){
    /* The game's localized STRINGs use UTF-16, including raw copy sources. */
    static const unsigned short labels[2][32]={u"Save And Apply",u"Speichern und Anwenden"};
    static const unsigned short changed[2][64]={u"Options Changed - Use Save And Apply",u"Geaendert - Speichern und Anwenden"};
    static const unsigned short saved[2][48]={u"Options Saved And Applied",u"Optionen Gespeichert Und Angewendet"};
    int german=V(0x27e70)==2048;
    if(!V(0x29564))return;
    if(V(0x29c0c))FN(0x29564,void,(void *,const unsigned short *))((void *)V(0x29c0c),labels[german]);
    for(int i=0;i<6;i++){
        void *target=(void *)V(0x2a3c8+4*i);
        if(target)FN(0x29564,void,(void *,const unsigned short *))(target,i?changed[german]:saved[german]);
    }
}
void isles_options_apply(char *base){
    isles_options_audio(base);
    /* Match the game's fixed 640x360 rendering and video_window scaling.
     * Do not recreate the level, renderer or gameplay processes. */
    int desktop_w=FN(0x2a5f0,int,(int))(0);
    int desktop_h=FN(0x2a5f0,int,(int))(1024);
    OptionsVec size,position;
    int style;
    if(V(0x2adb0)==1024){
        position=(OptionsVec){-1024,-1024,0};
        size=(OptionsVec){desktop_w+1024,desktop_h+1024,0};style=1024;
    }else{
        size=(OptionsVec){V(0x2ae44)+6*1024,V(0x2ae3c)+29*1024,0};
        position=(OptionsVec){(desktop_w-size.x)/2,(desktop_h-size.y)/2,0};style=240*1024;
    }
    FN(0x2af0c,int,(OptionsVec *,OptionsVec *,int,void *))(&position,&size,style,(void *)V(0x29eac));
    if(V(0x27ed4))*(int *)(V(0x27ed4)+32)=V(0x2ae20);
    /* Native readers update existing shared STRINGs, preserving panel owners. */
    static const int readers[]={0x408,0x414,0x378,0x37c,0x40c,0x460};
    for(unsigned i=0;i<sizeof(readers)/sizeof(readers[0]);i++)FN(readers[i],void,(void))();
    isles_options_labels(base);
    /* Return from confirmation/defaults to the normal Options panel. */
    FN(0x714,void,(void))();
}
