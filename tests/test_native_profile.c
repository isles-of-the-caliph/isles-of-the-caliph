#include "native_profile.c"
#include "mod_rules.c"
#include "profile_codec.c"
static unsigned char script[0x30000],sidecar[84],tempdata[84];
static char root[]="C:\\test\\Islands_of_the_Caliph";
static U engine_string[8],directory;
static U position,kind,native_version=1,sidecar_size;
static int failure,short_write,move_fail,native_writes;
#define CHECK(x) do{if(!(x))failure++;}while(0)
static int eq(const char *a,const char *b){while(*a && *a==*b){a++;b++;}return *a==*b;}
static U __attribute__((stdcall)) file_open(const char *p,U access,U share,void *sec,U mode,U flags,U templ){
 (void)share;(void)sec;(void)flags;(void)templ;position=0;
 if(eq(p,"C:\\test\\Islands_of_the_Caliph\\Save_1\\Save.txt")){CHECK(access==0x80000000 && mode==3);if(access!=0x80000000)native_writes++;kind=1;return 1;}
 if(eq(p,"C:\\test\\Islands_of_the_Caliph\\Save_1\\Isles.dat")){CHECK(access==0x80000000);kind=2;return sidecar_size?2:~0u;}
 if(eq(p,"C:\\test\\Islands_of_the_Caliph\\Save_1\\Isles.tmp")){CHECK(access==0x40000000 && mode==2);kind=3;return 3;}
 return ~0u;
}
static U __attribute__((stdcall)) file_size(U f,void *p){(void)p;return f==1?600:sidecar_size;}
static int __attribute__((stdcall)) file_read(U f,void *p,U size,U *got,void *ov){
 (void)ov;unsigned char *out=p;
 for(U i=0;i<size;i++)out[i]=f==1?(unsigned char)(position+i+native_version):sidecar[position+i];
 position+=size;*got=size;return 1;
}
static int __attribute__((stdcall)) file_close(U f){CHECK(f==kind);return 1;}
static int __attribute__((stdcall)) file_write(U f,const void *p,U size,U *got,void *ov){
 (void)ov;CHECK(f==3 && size==84);for(U i=0;i<size;i++)tempdata[i]=((unsigned char *)p)[i];*got=short_write?size-1:size;return 1;
}
static int __attribute__((stdcall)) file_move(const char *a,const char *b,U flags){
 (void)a;(void)b;CHECK(flags==9);if(move_fail)return 0;
 for(int i=0;i<84;i++)sidecar[i]=tempdata[i];sidecar_size=84;return 1;
}
static int __attribute__((stdcall)) file_delete(const char *p){(void)p;return 1;}
void _start(void){
 char *base=(char *)script;
 engine_string[3]=(U)root;directory=(U)engine_string;V(0x29014)=(U)&directory;V(0x2555c)=(U)file_open;V(0x25a04)=(U)file_size;V(0x26068)=(U)file_read;
 V(0x25490)=(U)file_close;V(0x26528)=(U)file_write;V(0x25f30)=(U)file_move;V(0x25658)=(U)file_delete;
 IslesProfile a,b;CHECK(isles_profile_load(base,1,&a));CHECK(!a.completed && !a.penalty_ms);
 isles_complete(&a);isles_defeat(&a,3,1);a.penalty_ms=60000;
 CHECK(isles_profile_save(base,1,&a,0));CHECK(isles_profile_load(base,1,&b));CHECK(b.completed && b.penalty_ms==60000 && isles_can_spawn(&b,3));
 short_write=1;a.penalty_ms=120000;CHECK(!isles_profile_save(base,1,&a,0));CHECK(isles_profile_load(base,1,&b) && b.penalty_ms==60000);
 short_write=0;move_fail=1;CHECK(!isles_profile_save(base,1,&a,0));CHECK(isles_profile_load(base,1,&b) && b.penalty_ms==60000);move_fail=0;
 native_version++;CHECK(!isles_profile_save(base,1,&a,0));CHECK(isles_profile_load(base,1,&b) && !b.completed && !b.penalty_ms);
 CHECK(isles_profile_save(base,1,&a,1));CHECK(isles_profile_load(base,1,&b) && b.completed && b.penalty_ms==120000);
 sidecar[70]^=1;CHECK(isles_profile_load(base,1,&b) && !b.completed);CHECK(!isles_profile_load(base,6,&b));CHECK(!native_writes);
 __asm__ volatile("int $0x80"::"a"(1),"b"(failure?1:0));__builtin_unreachable();
}
