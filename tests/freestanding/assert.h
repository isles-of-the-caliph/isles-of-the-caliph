/* Run the original assertion fixtures without a 32-bit system libc. */
static void isles_test_fail(const char *message) {
 unsigned length=0;while(message[length])length++;
 __asm__ volatile("int $0x80"::"a"(4),"b"(2),"c"(message),"d"(length):"memory");
 __asm__ volatile("int $0x80"::"a"(1),"b"(1));__builtin_unreachable();
}
#define ISLES_STRING_(x) #x
#define ISLES_STRING(x) ISLES_STRING_(x)
#define assert(x) do{if(!(x))isles_test_fail(__FILE__ ":" ISLES_STRING(__LINE__) ": " #x "\n");}while(0)
