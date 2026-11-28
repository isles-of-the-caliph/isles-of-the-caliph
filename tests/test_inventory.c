/* Whole-record preservation and equipment references, against the Rust sorter. */
#include <assert.h>
static unsigned char data[0x30000];
#undef V
#define V(o) (*(int *)(data+(o)))
#define ITEM(i,f) V(0x2763c+(i)*40+(f)*4)
extern void inventory_sort(char *);
extern int inventory_group(int,int);
extern void inventory_frame(char *);
static int z,focus=1024,mouse,screen[3]={640*1024,360*1024,0},panel[8],position[3];
static int refreshes,counts,labels,merchant_counts,merchant_edges;
static int equipped_edges[4],equipped_color[4][3];
static int marker_calls,markers[4][3];
static void set_button(int pan,int number,int type,int x,int y,int b1,int b2,int b3,int b4,int a,int b,int c){
 assert(pan==(int)panel && type==1024 && number>=39*1024 && number<=42*1024);
 assert(b1==b2 && b1==b3 && b1==b4 && !a && !b && !c);
 int i=number/1024-39;markers[i][0]=x;markers[i][1]=y;markers[i][2]=b1;marker_calls++;
}
static const char *retained_count;
static void refresh(void){refreshes++;V(0x29084)=1024;}
static void select_item(int a,int b,int c,int d,int e,int f){(void)a;(void)b;(void)c;(void)d;(void)e;(void)f;}
static void mode(const char *font,int flags,int height,int alpha){(void)font;(void)flags;(void)height;(void)alpha;}
static void quad(void *b,int *p,void *o,int *s,void *scale,int *color,int alpha,int flags){
 if(!V(0x28044))for(int i=0;i<4;i++)if(p[0]==(365+i/2*123)*1024 && p[1]==(32+i%2*41)*1024 && s[0]==38*1024){
  equipped_edges[i]++;for(int c=0;c<3;c++)equipped_color[i][c]=color[c];
 }
 if(p[0]>=365*1024 && p[0]<620*1024)merchant_edges++;
 (void)b;(void)p;(void)o;(void)s;(void)scale;(void)color;(void)alpha;(void)flags;
}
static void text(const char *s,int x,int y,int *color){
 (void)x;(void)y;(void)color;
 if(s[0]=='3' && s[1]==' ' && !s[2]){counts++;retained_count=s;if(x>=364*1024)merchant_counts++;}
 if(s[0]=='[')labels++;
}
int main(void) {
 int categories[36]={54,12,0,52,55,59,51,20,56,19,12,52};
 int snapshot[36][10], first[360];
 for(int i=0;i<36;i++) {
  for(int f=0;f<10;f++) ITEM(i,f)= (f==0?categories[i]*1024:(i+1)*10000+f);
  ITEM(i,8)=i==6?1024:0; /* Protected letter must sort before weapons. */
  ITEM(i,9)=i+1; /* identity sentinel, including empty slots */
  for(int f=0;f<10;f++)snapshot[i][f]=ITEM(i,f);
 }
 int offsets[]={0x26cf8,0x29054,0x26608,0x27358,0x29084};
 int identities[]={2,9,4,12,7};
 for(int i=0;i<5;i++)V(offsets[i])=identities[i]*1024;
 inventory_sort((char*)data);
 int seen[36]={0},previous=-1;
 for(int i=0;i<36;i++) {
  int id=ITEM(i,9)-1;assert(id>=0 && id<36 && !seen[id]++);
  for(int f=0;f<10;f++)assert(ITEM(i,f)==snapshot[id][f]);
  int rank=inventory_group(ITEM(i,0),ITEM(i,8));assert(rank>=previous);previous=rank;
 }
 assert(ITEM(0,9)==5 && ITEM(1,9)==7); /* Stable order within a group. */
 for(int i=0;i<5;i++)assert(ITEM(V(offsets[i])/1024-1,9)==identities[i]);
 assert(V(0x2907c)==(31+(V(0x29084)/1024-1)%6*41)*1024);
 assert(V(0x29080)==(31+(V(0x29084)/1024-1)/6*41)*1024);
 for(int i=0;i<360;i++)first[i]=V(0x2763c+i*4);
 inventory_sort((char*)data);
 for(int i=0;i<360;i++)assert(first[i]==V(0x2763c+i*4));
 assert(inventory_group(12*1024,1024)==0);
 assert(inventory_group(12*1024,0)==1);
 assert(inventory_group(52*1024,0)==2);
 assert(inventory_group(59*1024,0)==3);
 assert(inventory_group(56*1024,0)==4);
 assert(inventory_group(0,1024)==5);
 /* Zero/invalid equipment refs must not become real slots. */
 V(0x26cf8)=0;V(0x29054)=37*1024;inventory_sort((char*)data);
 assert(V(0x26cf8)==0 && V(0x29054)==37*1024);
 /* Exercise real frame gating, stack labels, and one sort per key press. */
 for(int i=0;i<360;i++)V(0x2763c+i*4)=0;
 ITEM(0,0)=54*1024;ITEM(0,6)=3*1024;ITEM(1,0)=12*1024;ITEM(1,6)=3*1024;
 V(0x275c0)=1024;V(0x275c8)=(int)panel;panel[7]=16384;
 V(0x27e5c)=(int)&z;V(0x2afb0)=(int)&focus;V(0x2809c)=(int)&mouse;
 V(0x29034)=(int)screen;V(0x280b8)=(int)position;
 V(0x26b2c)=(int)quad;V(0x26b34)=(int)mode;V(0x26b30)=(int)text;
 V(0x28560)=(int)set_button;V(0x27498)=123;V(0x27544)=456;
 V(0x6e0)=(int)refresh;V(0x5d0)=(int)select_item;V(0x29084)=1024;
 inventory_frame((char*)data);assert(counts==1 && labels==1 && refreshes==0);
 assert(retained_count && retained_count[0]=='3' && retained_count[1]==' ');
 z=1024;V(0x27bf0)=1024;inventory_frame((char*)data);assert(refreshes==0);
 V(0x27bf0)=0;inventory_frame((char*)data);assert(refreshes==0); /* no delayed sort */
 z=0;inventory_frame((char*)data);z=1024;inventory_frame((char*)data);
 assert(refreshes==1 && ITEM(0,0)==12*1024 && V(0x29084)==2048);
 inventory_frame((char*)data);assert(refreshes==1);
 z=0;inventory_frame((char*)data);z=1024;V(0x28044)=1024;V(0x2ad9c)=1024;
 inventory_frame((char*)data);assert(refreshes==1); /* quantity entry blocks sorting */
 V(0x28044)=0;V(0x2ad9c)=0;z=0;inventory_frame((char*)data);focus=0;z=1024;
 inventory_frame((char*)data);assert(refreshes==1);
 focus=1024;z=0;inventory_frame((char*)data);
 position[0]=(200-15)*1024;position[1]=(22-16)*1024;mouse=1024;
 inventory_frame((char*)data);assert(refreshes==2);
 inventory_frame((char*)data);assert(refreshes==2);
 /* Regression: hammer at column 3/row 4, helm at column 3/row 6.
    Persistent native buttons must move, including on repeated sorting. */
 mouse=0;z=0;inventory_frame((char*)data);
 for(int i=0;i<360;i++)V(0x2763c+i*4)=0;
 ITEM(20,0)=12*1024;ITEM(32,0)=52*1024;
 V(0x26cf8)=21*1024;V(0x27358)=33*1024;
 V(0x29054)=0;V(0x26608)=37*1024;V(0x29084)=21*1024;
 markers[0][0]=markers[3][0]=113*1024;
 markers[0][1]=154*1024;markers[3][1]=236*1024;
 int calls=marker_calls;z=1024;inventory_frame((char*)data);
 assert(marker_calls==calls+4);
 assert(markers[0][0]==31*1024 && markers[0][1]==31*1024 && markers[0][2]==123);
 assert(markers[3][0]==72*1024 && markers[3][1]==31*1024 && markers[3][2]==123);
 assert(markers[1][2]==456 && markers[2][2]==456);
 z=0;inventory_frame((char*)data);z=1024;inventory_frame((char*)data);
 assert(marker_calls==calls+8 && markers[0][0]==31*1024 && markers[3][0]==72*1024);
 /* A valid reference to an empty slot must not leave an outline either. */
 V(0x26cf8)=36*1024;z=0;inventory_frame((char*)data);z=1024;inventory_frame((char*)data);
 assert(markers[0][2]==456);
 /* Trading renders both grids and preserves merchant stock and selection. */
 int stock[360],merchant_panel[8]={0},input_panel[8]={0};
 merchant_panel[7]=16384;V(0x2804c)=(int)merchant_panel;V(0x28044)=1024;
 V(0x273d8)=(int)input_panel;
 V(0x2a76c)=54*1024;V(0x2a76c+24)=3*1024;
 V(0x2a76c+40)=12*1024;V(0x2a76c+60)=3*1024;
 for(int i=0;i<360;i++)stock[i]=V(0x2a76c+i*4);
 V(0x29084)=70*1024;z=0;inventory_frame((char*)data);
 int before=refreshes,mc=merchant_counts,me=merchant_edges;
 z=1024;inventory_frame((char*)data);
 assert(refreshes==before+1 && merchant_counts==mc+1 && merchant_edges>=me+8);
 assert(V(0x29084)==70*1024 && V(0x2907c)==487*1024 && V(0x29080)==236*1024);
 for(int i=0;i<360;i++)assert(stock[i]==V(0x2a76c+i*4));
 /* Native number-entry flag clears before its panel closes: guard both. */
 mc=merchant_counts;me=merchant_edges;int oldlabels=labels,oldcounts=counts;
 input_panel[7]=16384;z=0;inventory_frame((char*)data);z=1024;inventory_frame((char*)data);
 assert(refreshes==before+1 && merchant_counts==mc+2 && merchant_edges>me);
 assert(labels==oldlabels && counts>oldcounts);
 input_panel[7]=0;inventory_frame((char*)data);assert(refreshes==before+1);
 z=0;inventory_frame((char*)data);z=1024;inventory_frame((char*)data);
 assert(refreshes==before+2);
 /* Modal overlap: suppress only intersecting cells, retain the rest. */
 for(int i=0;i<360;i++){V(0x2763c+i*4)=0;V(0x2a76c+i*4)=0;}
 ITEM(0,0)=54*1024;ITEM(0,6)=3*1024; /* outside both dialogs */
 ITEM(16,0)=54*1024;ITEM(16,6)=3*1024; /* under quantity dialog */
 V(0x2a76c+12*40)=54*1024;V(0x2a76c+12*40+24)=3*1024;
 int dlg[8]={0};V(0x26a74)=(int)dlg;
 input_panel[7]=16384;oldcounts=counts;me=merchant_edges;
 inventory_frame((char*)data);assert(counts==oldcounts+1 && merchant_edges==me);
 input_panel[7]=0;dlg[7]=16384;oldcounts=counts;me=merchant_edges;
 inventory_frame((char*)data);assert(counts==oldcounts+2 && merchant_edges==me);
 dlg[7]=0;oldcounts=counts;inventory_frame((char*)data);assert(counts==oldcounts+3);
 /* Equipment references use the same grade palette, no empty/invalid remnants. */
 V(0x28044)=0;V(0x27358)=1024;V(0x26608)=2048;V(0x26cf8)=3072;V(0x29054)=4096;
 for(int i=0;i<4;i++){ITEM(i,0)=(i==2?12:52)*1024;ITEM(i,5)=(i%3+1)*1024;equipped_edges[i]=0;}
 inventory_frame((char*)data);
 for(int i=0;i<4;i++)assert(equipped_edges[i]==1);
 assert(equipped_color[0][0]==157*1024 && equipped_color[0][2]==157*1024);
 assert(equipped_color[1][0]==0 && equipped_color[1][1]==255*1024 && equipped_color[1][2]==30*1024);
 assert(equipped_color[2][0]==221*1024 && equipped_color[2][1]==112*1024 && equipped_color[2][2]==0);
 V(0x27358)=0;V(0x26608)=37*1024;ITEM(2,0)=0;V(0x29054)=-1024;
 inventory_frame((char*)data);for(int i=0;i<4;i++)assert(equipped_edges[i]==1);
 V(0x27358)=1024;V(0x26cf8)=4096;dlg[7]=16384;inventory_frame((char*)data);
 /* Dialogue overlaps both top equipment icons, so neither draws above it. */
 assert(equipped_edges[0]==1 && equipped_edges[2]==1);
 return 0;
}
