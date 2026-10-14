#include "extension_loader.c"
int runtime_rebind(char *base,int original,int kind){
    Loader *s=LOADER(base);
    if(s->magic==0x49534c32 && s->module){
        U *h=(U *)s->module;
        return ((int (*)(char *,int,int))(s->module+h[5]))(base,original,kind);
    }
    return ((int (*)(char *,int,int))(base+0x195662-0x45))(base,original,kind);
}
void runtime_event(char *base,char *frame,int event){
    Loader *s=LOADER(base);
    if(s->magic==0x49534c32 && s->module){
        U *h=(U *)s->module;
        ((void (*)(char *,char *,int))(s->module+h[11]))(base,frame,event);
    }else{
        V(0x1966c0-0x45+32)=event;V(0x1966c0-0x45+36)=*(U *)frame;
    }
}

void runtime_options(char *base,int event){
    Loader *s=LOADER(base);
    if(s->magic!=0x49534c32)extension_tick(base,0);
    if(s->module){
        U *h=(U *)s->module;
        ((void (*)(char *,char *,int))(s->module+h[11]))(base,0,event);
    }else if(event==8){
        ((void (*)(void))(base+0x23e8cb-0x45))();
    }
}
