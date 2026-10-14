/* Small loader occupying verified spare move_me space. The optional extension
 * is mod-owned, position-independent i386 code; original controller is fallback.
 * Win32 functions use stdcall, native integers and resolved game import slots. */
typedef unsigned int U;
#define V(o) (*(U *)(base+(o)))
#define API(o,ret,args) ((ret (__attribute__((stdcall)) *)args)V(o))
typedef struct { U magic, module, error, calls, menu_open, flags, pitch_limit; } Loader;
#define LOADER(base) ((Loader *)((base)+0x1966c0-0x45))
void extension_tick(char *base,char *frame){
    Loader *s=LOADER(base);
    if(s->magic!=0x49534c32){
        s->magic=0x49534c32;s->module=0;s->error=0;s->calls=0;
        s->menu_open=0;s->flags=127;s->pitch_limit=80;
        volatile char path[10];
        path[0]='i';path[1]='s';path[2]='l';path[3]='e';path[4]='s';
        path[5]='.';path[6]='b';path[7]='i';path[8]='n';path[9]=0;
        U file=API(0x2555c,U,(char *,U,U,void *,U,U,U))((char *)path,0x80000000,1,0,3,0,0);
        if(file==~0u){s->error=1;return;}
        U size=API(0x25a04,U,(U,void *))(file,0),got=0;
        unsigned char *data=0;
        if(size>=32 && size<=49152)data=API(0x264c0,void *,(void *,U,U,U))(0,65536,0x3000,4);
        if(!data){API(0x25490,int,(U))(file);s->error=2;return;}
        int ok=API(0x26068,int,(U,void *,U,U *,void *))(file,data,size,&got,0);
        API(0x25490,int,(U))(file);
        U *header=(U *)data;
        U hash=2166136261u;
        #ifdef ISLES_RUNTIME
        for(U i=0;i<size;i++)if(i<16 || i>=20)hash=(hash^data[i])*16777619u;
#else
        for(U i=32;i<size;i++)hash=(hash^data[i])*16777619u;
#endif
        if(!ok || got!=size || header[0]!=0x49534c32 || header[1]!=
#ifdef ISLES_RUNTIME
           2
#else
           1
#endif
            || header[2]!=size
           || header[3]<32 || header[3]>=size || header[4]!=hash){
            API(0x264c8,int,(void *,U,U))(data,0,0x8000);s->error=3;return;
        }
        #ifdef ISLES_RUNTIME
        if(header[3]<64 || header[5]<64 || header[5]>=size || header[6]<64 || header[6]>=size || header[11]<64 || header[11]>=size){
            API(0x264c8,int,(void *,U,U))(data,0,0x8000);s->error=3;return;
        }
        /* Windows DEP requires execution permission for initialization too.
         * Temporarily RX code cannot be relocated, so use RWX only here;
         * immediately seal code RX below, before publishing the module. */
        U initial=0;
        if(!API(0x264d4,int,(void *,U,U,U *))(data,49152,0x40,&initial)
           || !((int (*)(char *,unsigned char *,U))(data+header[6]))(base,data,size)){
            API(0x264c8,int,(void *,U,U))(data,0,0x8000);s->error=5;return;
        }
#endif
        U previous=0;
        /* Module code and immutable data precede a page-aligned RW state area. */
        if(!API(0x264d4,int,(void *,U,U,U *))(data,49152,0x20,&previous)){
            API(0x264c8,int,(void *,U,U))(data,0,0x8000);s->error=4;return;
        }
        API(0x25850,int,(U,void *,U))(~0u,data,size);
        s->module=(U)data;
    }
    if(s->module){
        U *h=(U *)s->module;
        ((void (*)(char *,char *))(s->module+h[3]))(base,frame);
        ++s->calls;
    }
}
