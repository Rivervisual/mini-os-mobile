// Kontrak os-init <-> compositor. Harus sama dengan crates/mini-gfx (ada tes yang membandingkan).
#define GFX_VERSION 8

#define OP_GRAD 1
#define OP_RRECT 2
#define OP_TEXDEF 3
#define OP_MASK 4
#define OP_RING 5
#define OP_IMGDEF 6
#define OP_TARGET 7
#define OP_END 8
#define OP_QUAD 9
#define OP_HOLE 10
#define OP_CLIP 11
#define OP_BOX 12
#define OP_SHADOW 13

#define REQ_APP 1
#define REQ_SEQUENCE 2
#define REQ_APP_SAME 4
#define REQ_APP_HANDLE 8

#define REPLY_READY 'R'
#define REPLY_SHOWN 'K'
#define REPLY_REJECTED 'E'
