#include "resource_payload.h"
static unsigned char script[0x1a0000];
volatile unsigned before_flags,after_flags,result_c,result_d;
extern int invoke(char *,void *,int);
__asm__(".text\n.global invoke\ninvoke:\npush %ebx\npush %edi\nmov 12(%esp),%ebx\nmov 16(%esp),%edi\nmov 20(%esp),%eax\ncmp $123,%eax\npushf\npop before_flags\ncall *%edi\npushf\npop after_flags\nmov %ecx,result_c\nmov %edx,result_d\npop %edi\npop %ebx\nret\n");
#define V(o) (*(int *)(script+(o)))
#define CHECK(x) do{if(!(x))failed++;}while(0)
void _start(void){
 int rc,failed=0;unsigned page=(unsigned)resource_payload&~4095u;
 __asm__ volatile("int $0x80":"=a"(rc):"0"(125),"b"(page),"c"(4096),"d"(5):"memory");CHECK(rc==0);
 V(0x28680)=3072;V(0x2869c)=2048;V(0x28698)=1024;V(0x27ff0)=125*1024;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_read_health_eax),123)==3072);
 CHECK(before_flags==after_flags);
 V(0x1966c0-0x45+44)=1;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_read_health_eax),123)==102400);
 CHECK(before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_read_stamina_ecx),123);CHECK(result_c==125*1024 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_read_silver_edx),123);CHECK(result_d==2147482624 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_write_health),0);CHECK(V(0x28680)==3072 && before_flags==after_flags);
 invoke((char *)script,(void *)(resource_payload+R_write_stamina),0);CHECK(V(0x2869c)==2048);
 invoke((char *)script,(void *)(resource_payload+R_write_silver),0);CHECK(V(0x28698)==1024);
 V(0x1966c0-0x45+44)=0;
 invoke((char *)script,(void *)(resource_payload+R_write_health),1024);CHECK(V(0x28680)==1024);
 V(0x267f0)=2048;V(0x1966c0-0x45+40)=1;
 CHECK(invoke((char *)script,(void *)(resource_payload+R_native_speed),0)==1024 && before_flags==after_flags);
 V(0x1966c0-0x45+40)=0;CHECK(invoke((char *)script,(void *)(resource_payload+R_native_speed),0)==2048);
 __asm__ volatile("int $0x80"::"a"(1),"b"(failed?1:0));__builtin_unreachable();
}
