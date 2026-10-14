#include "native_options.c"
static char script[0x30000],panel[80];
static unsigned short label[64];
static int failed,reads,returned,fullscreen;
#define CHECK(x) do{if(!(x))failed++;}while(0)
static int tunes,levels[8];
static int playing(int handle){return handle>=1 && handle<=8;}
static int tune_sound(int handle,int volume,int speed,int pan){
    CHECK(speed==0 && pan==0);levels[handle-1]=volume;tunes++;return 1;
}
static int metrics(int axis){return (axis?1080:1920)*1024;}
static int window(OptionsVec *pos,OptionsVec *size,int style,void *title){
    CHECK(title==(void *)42);
    if(fullscreen){CHECK(pos->x==-1024 && pos->y==-1024 && size->x==1921*1024 && size->y==1081*1024 && style==1024);}
    else{CHECK(size->x==1286*1024 && size->y==749*1024 && pos->x==317*1024 && pos->y==331*512 && style==240*1024);}
    return 1024;
}
static void copy(void *target,const unsigned short *text){unsigned short *out=target;while((*out++=*text++));}
static void reader(void){reads++;}
static void back(void){returned++;}
void _start(void){
    char *base=script;
    V(0x2a5f0)=(int)metrics;V(0x2af0c)=(int)window;V(0x29564)=(int)copy;
    V(0x29c0c)=(int)label;V(0x27ed4)=(int)panel;V(0x29eac)=42;
    int offsets[]={0x408,0x414,0x378,0x37c,0x40c,0x460};
    for(int i=0;i<6;i++)V(offsets[i])=(int)reader;
    V(0x714)=(int)back;V(0x2ae44)=1280*1024;V(0x2ae3c)=720*1024;
    V(0x2ae20)=42*1024;V(0x27e70)=1024;
    isles_options_apply(base);
    CHECK(reads==6 && returned==1 && *(int *)(panel+32)==42*1024 && label[0]=='S' && label[1]=='a');
    fullscreen=1;V(0x2adb0)=1024;V(0x27e70)=2048;V(0x2ae20)=0;
    isles_options_apply(base);
    CHECK(reads==12 && returned==2 && !*(int *)(panel+32) && label[1]=='p');
    V(0x2930c)=(int)playing;V(0x293c8)=(int)tune_sound;
    int handles[]={0x28228,0x265a4,0x268b8,0x26668,0x27f60,0x2afa8,0x282d0,0x28f08};
    for(int i=0;i<8;i++)V(handles[i])=i+1;
    V(0x28254)=80*1024;V(0x268bc)=30*1024;V(0x2666c)=20*1024;
    V(0x27f64)=60*1024;V(0x2afac)=120*1024;V(0x282d4)=240*1024;
    V(0x273e4)=1024;
    *(float *)(base+0x27f30)=.5f;*(float *)(base+0x28258)=.25f;
    isles_options_audio(base);
    CHECK(tunes==8 && levels[0]==20*1024 && levels[1]==25*1024);
    CHECK(levels[2]==15*1024 && levels[3]==10*1024 && levels[4]==25*1024);
    CHECK(levels[5]==1 && levels[6]==1 && levels[7]==12800);
    isles_options_audio(base);CHECK(tunes==8);
    *(float *)(base+0x28258)=0;isles_options_audio(base);
    CHECK(tunes==9 && levels[0]==1 && levels[1]==25*1024);
    *(float *)(base+0x27f30)=0;isles_options_audio(base);
    CHECK(tunes==16);for(int i=0;i<8;i++)CHECK(levels[i]==1);
    *(float *)(base+0x28258)=1;isles_options_audio(base);
    CHECK(tunes==17 && levels[0]==80*1024 && levels[1]==1);
    V(0x265a4)=999;*(float *)(base+0x27f30)=1;isles_options_audio(base);
    CHECK(tunes==23 && levels[1]==1 && levels[2]==30*1024);
    __asm__ volatile("int $0x80"::"a"(1),"b"(failed?1:0));__builtin_unreachable();
}
