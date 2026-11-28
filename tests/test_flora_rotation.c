/* Execute the installed instruction bytes with cdecl engine API mocks. */
typedef unsigned int U;
static unsigned char memory[0x197000] __attribute__((aligned(4096)));
static unsigned char entity[640],camera[100];static U scratch[4];
static char filename[80],morphed[80];static int files,morphs;
#include "flora_payload.h"
static void put(unsigned char *p,U o,U v){*(U*)(p+o)=v;}
static U get(unsigned char *p,U o){return *(U*)(p+o);}
static void copy(char *a,const char*b){while((*a++=*b++));}
static int same(const char*a,const char*b){while(*a&&*a==*b){a++;b++;}return *a==*b;}
static U file(U *dst,unsigned char *e){files++;copy(filename,(char*)get(e,600));dst[3]=(U)filename;return (U)dst;}
static U prefix(char *a,char *b){while(*b){int x=*a++|32,y=*b++|32;if(x!=y)return 0;}return 1024;}
static U morph(unsigned char *e,char *name){morphs++;copy(morphed,name);put(e,600,(U)morphed);return (U)e;}
extern void invoke(void*,void*);
__asm__(".globl invoke\ninvoke: push %ebp;push %ebx;push %esi;push %edi;mov 20(%esp),%ebx;call *24(%esp);pop %edi;pop %esi;pop %ebx;pop %ebp;ret");
static void frame(int fixed){put(memory,0x1966c0-69+20,fixed?128:0);invoke(memory,memory+0x6023b-69);}
static int test(const char *name,int scenery){
 put(entity,600,(U)name);put(entity,28,123*1024);files=morphs=0;
 frame(0);if(files!=1||morphs||get(entity,28)!=(U)(-135*1024))return 1;
 frame(1);if(morphs!=scenery||get(entity,28)!=(U)(scenery?0:-135*1024))return 2;
 frame(1);if(morphs!=scenery)return 3;
 frame(0);if(morphs!=2*scenery||!same((char*)get(entity,600),name)||get(entity,28)!=(U)(-135*1024))return 4;
 frame(0);if(morphs!=2*scenery)return 5;
 return 0;
}
static int run(void){
 U a=(U)memory,n=sizeof(memory),prot=7;int r;
 __asm__ volatile("int $0x80":"=a"(r):"a"(125),"b"(a),"c"(n),"d"(prot):"memory");if(r)return 1;
 for(U i=0;i<sizeof(flora_0);i++)memory[0x6023b-69+i]=flora_0[i];memory[0x6035f-69]=0xc3;
 for(U i=0;i<sizeof(flora_1);i++)memory[0x195f80-69+i]=flora_1[i];
 put(memory,0x26c10,1);put(memory,0x27f4c,0);put(memory,0x2825c,(U)(memory+100));put(memory,100,(U)entity);
 put(memory,0x267c0,(U)(memory+104));put(memory,104,(U)camera);put(camera,52,45*1024);
 put(memory,0x2fa68,(U)scratch);put(memory,0x29768,(U)file);put(memory,0x2955c,(U)prefix);put(memory,0x26c60,(U)morph);
 const char *flora[]={"tree_001.mdl","Tree_007.mdl","Rock_001.mdl","Rock_008.mdl","bush_003.mdl","Cactus_003.mdl","grass_001.mdl","grass$002.mdl","grass$003.mdl","tree$002.mdl","tree$003.mdl","atol_tree_1.mdl","atol_bush_1.mdl","jungle_tree_001.mdl","Desert_tree$001.mdl","corn_001.mdl"};
 for(U i=0;i<sizeof(flora)/sizeof(*flora);i++)if(test(flora[i],1))return 10+i;
 const char *other[]={"quest_man.mdl","ghoul.mdl","door_001.mdl","tree_icon_001.mdl","rock_icon.mdl","Rock_Iron_Ore.mdl","atol_ground_grass.mdl","reef_grass.mdl","jungle_statue_001.mdl","pillar_001.mdl","boat_001.mdl"};
 for(U i=0;i<sizeof(other)/sizeof(*other);i++)if(test(other[i],0))return 40+i;
 put(memory,0x26c10,0);put(entity,28,777);files=morphs=0;frame(1);if(files||morphs||get(entity,28)!=777)return 70;
 put(memory,0x26c10,1);put(memory,0x27f4c,1024);frame(1);if(files||morphs||get(entity,28)!=777)return 71;
 return 0;
}
void _start(void){int result=run();__asm__ volatile("int $0x80"::"a"(1),"b"(result));__builtin_unreachable();}
