#ifndef ISLES_PROFILE_CODEC_H
#define ISLES_PROFILE_CODEC_H
#include "mod_rules.h"
/* Explicit little-endian format, never dump a compiler's struct layout. */
#define ISLES_PROFILE_BYTES 84
int isles_encode(const IslesProfile *p,unsigned char out[ISLES_PROFILE_BYTES]);
int isles_decode(IslesProfile *p,const unsigned char *in,unsigned size,
                 IslesU32 expected_lo,IslesU32 expected_hi);
#endif
