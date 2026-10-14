/* Execute the actual injected i386 gate, including its frame ABI and branches,
 * in isolated memory. Never attaches to or changes the running game. */
#include "test_enemy_payload.h"
static int frame[32];
extern int call_gate(void *entry,int *frame);
__asm__(".text\n.global call_gate\ncall_gate:\npush %ebp\nmov 12(%esp),%ebp\ncall *8(%esp)\npop %ebp\nret\n");
static void copy(unsigned char *to,const unsigned char *from,int n) {while(n--)*to++=*from++;}
void _start(void) {
    int args[6]={0,0x1a0000,7,0x22,-1,0};
    unsigned char *mem;
    __asm__ volatile("int $0x80":"=a"(mem):"a"(90),"b"(args):"memory");
    int failures=0;
    if((unsigned)mem>=0xfffff000u)failures=1;
    else {
        copy(mem+0x194300,payload,sizeof(payload));copy(mem+0x89b84,gate,sizeof(gate));
        /* Native approve/reject continuations become observable return values. */
        const unsigned char yes[]={0xb8,1,0,0,0,0xc3},no[]={0x31,0xc0,0xc3};
        copy(mem+0x89bfd,yes,sizeof(yes));copy(mem+0x89c38,no,sizeof(no));
        for(int x=-18000;x<=18000;x+=137)for(int y=-18000;y<=18000;y+=139) {
            frame[8]=x;frame[9]=y;
            int expected=(long long)x*x+(long long)y*y<17408LL*17408;
            if(call_gate(mem+0x89b84,frame)!=expected)failures++;
        }
        int cases[][3]={{0,0,1},{16384,0,1},{0,16384,1},{11585,11585,1},
          {12288,8192,1},{16384,6144,0},{16384,16384,0},{17408,0,0},
          {17407,0,1},{-17408,0,0},{0,2147483647,0},{-2147483647,0,0}};
        for(unsigned i=0;i<sizeof(cases)/sizeof(cases[0]);i++) {
            frame[8]=cases[i][0];frame[9]=cases[i][1];
            if(call_gate(mem+0x89b84,frame)!=cases[i][2])failures++;
        }
    }
    __asm__ volatile("int $0x80"::"a"(1),"b"(failures?1:0));__builtin_unreachable();
}
