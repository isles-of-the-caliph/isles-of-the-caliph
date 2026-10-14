#include "native_profile.h"
#include "profile_codec.h"
typedef unsigned int U;
#define V(o) (*(U *)(base+(o)))
#define API(o,ret,args) ((ret (__attribute__((stdcall)) *)args)V(o))
static int path_for(char *base,int slot,char *out,const char *name){
    if(slot<1 || slot>5)return 0;
    /* save_dir is an engine STRING **; chars are at STRING + 12.
     * It already includes Islands_of_the_Caliph (including custom paths). */
    U *directory=(U *)V(0x29014);if(!directory || !*directory)return 0;
    const char *root=*(const char **)(*directory+12);if(!root)return 0;
    unsigned n=0;while(root[n] && n<200){out[n]=root[n];++n;}
    if(n==200)return 0;
    const char *tail="\\Save_";
    while(*tail)out[n++]=*tail++;
    out[n++]='0'+slot;out[n++]='\\';
    while(*name)out[n++]=*name++;out[n]=0;return 1;
}
static U open_read(char *base,const char *path){return API(0x2555c,U,(const char *,U,U,void *,U,U,U))(path,0x80000000,1,0,3,0,0);}
static void close_file(char *base,U file){API(0x25490,int,(U))(file);}
static int identity(char *base,int slot,U *lo,U *hi){
    char path[256];if(!path_for(base,slot,path,"Save.txt"))return 0;
    U f=open_read(base,path);if(f==~0u)return 0;
    U size=API(0x25a04,U,(U,void *))(f,0),a=2166136261u,b=5381u;
    if(!size || size>2*1024*1024){close_file(base,f);return 0;}
    unsigned char buffer[256];U left=size;
    while(left){
        U n=left<256?left:256,got=0;
        if(!API(0x26068,int,(U,void *,U,U *,void *))(f,buffer,n,&got,0) || got!=n){close_file(base,f);return 0;}
        for(U i=0;i<n;i++){a=(a^buffer[i])*16777619u;b=(b*33u)^buffer[i];}left-=n;
    }
    close_file(base,f);*lo=a;*hi=b^size;return a || (b^size);
}
int isles_profile_load(char *base,int slot,IslesProfile *p){
    U lo,hi;if(!identity(base,slot,&lo,&hi))return 0;
    isles_defaults(p,lo,hi);
    char path[256];if(!path_for(base,slot,path,"Isles.dat"))return 0;
    U f=open_read(base,path);if(f==~0u)return 1;
    unsigned char data[ISLES_PROFILE_BYTES];U size=API(0x25a04,U,(U,void *))(f,0),got=0;
    int ok=size==sizeof(data) && API(0x26068,int,(U,void *,U,U *,void *))(f,data,sizeof(data),&got,0);
    close_file(base,f);
    /* Corrupt/stale sidecars cannot carry settings or unlocks into a save. */
    if(ok && got==sizeof(data))isles_decode(p,data,sizeof(data),lo,hi);
    return 1;
}
int isles_profile_save(char *base,int slot,IslesProfile *p,int rebind){
    U lo,hi;if(!identity(base,slot,&lo,&hi))return 0;
    if(!rebind && (lo!=p->profile_id_lo || hi!=p->profile_id_hi))return 0;
    IslesProfile next=*p;next.profile_id_lo=lo;next.profile_id_hi=hi;
    unsigned char data[ISLES_PROFILE_BYTES];if(!isles_encode(&next,data))return 0;
    char temp[256],dest[256];
    if(!path_for(base,slot,temp,"Isles.tmp") || !path_for(base,slot,dest,"Isles.dat"))return 0;
    U f=API(0x2555c,U,(const char *,U,U,void *,U,U,U))(temp,0x40000000,0,0,2,0,0);
    if(f==~0u)return 0;
    U got=0;int ok=API(0x26528,int,(U,const void *,U,U *,void *))(f,data,sizeof(data),&got,0);
    close_file(base,f);
    if(!ok || got!=sizeof(data) || !API(0x25f30,int,(const char *,const char *,U))(temp,dest,9)){
        API(0x25658,int,(const char *))(temp);return 0;
    }
    *p=next;return 1;
}
