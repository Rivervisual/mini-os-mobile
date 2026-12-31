// Menyiapkan lingkungan bionic tanpa Android berjalan. Dijalankan di dalam chroot.
//
//   envd [nama=nilai ...] [berkas.prop ...]
//
// 1. Membuat binder, hwbinder, vndbinder pada binderfs di /dev/binderfs.
// 2. Membuat area property di /dev/__properties__ (tugas `init` di Android).
//    Nilai pertama yang menang, jadi penimpa ditaruh sebelum berkas.
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <unistd.h>

#include <linux/android/binderfs.h>

static int binder_nodes(void) {
    // Kernel non-binderfs (mis. 4.14): /dev/binder, /dev/hwbinder, /dev/vndbinder sudah ada langsung.
    if (access("/dev/binder", F_OK) == 0 && access("/dev/hwbinder", F_OK) == 0 && access("/dev/vndbinder", F_OK) == 0) {
        chmod("/dev/binder", 0666);
        chmod("/dev/hwbinder", 0666);
        chmod("/dev/vndbinder", 0666);
        return 0;
    }
    int ctl = open("/dev/binderfs/binder-control", O_RDONLY | O_CLOEXEC);
    if (ctl < 0) { perror("binder-control"); return 1; }
    const char *names[] = {"binder", "hwbinder", "vndbinder"};
    for (int i = 0; i < 3; i++) {
        struct binderfs_device d = {0};
        strcpy(d.name, names[i]);
        if (ioctl(ctl, BINDER_CTL_ADD, &d) && errno != EEXIST) { perror(names[i]); return 1; }
        char path[64], link[64];
        snprintf(path, sizeof path, "/dev/binderfs/%s", names[i]);
        snprintf(link, sizeof link, "/dev/%s", names[i]);
        chmod(path, 0666);
        if (symlink(path + 5, link) && errno != EEXIST) { perror(link); return 1; }
    }
    close(ctl);
    return 0;
}

// property_info paling kecil yang sah: satu konteks dan satu tipe untuk semua nama.
// Susunannya mengikuti libpropertyinfoparser AOSP (semua offset dari awal berkas).
static int property_info(void) {
    static const char context[] = "u:object_r:default_prop:s0";
    static const char type[] = "string";
    static const char root[] = "root";
    struct {
        uint32_t version, min_version, size, contexts, types, root_node;
        uint32_t num_contexts, context_at;
        uint32_t num_types, type_at;
        uint32_t property_entry, children, children_at, prefixes, prefixes_at, exact, exact_at;
        uint32_t name_at, name_len, context_index, type_index;
        char context[sizeof context], type[sizeof type], root[sizeof root];
    } f = {0};
#define AT(m) ((uint32_t)__builtin_offsetof(__typeof__(f), m))
    f.version = f.min_version = 1;
    f.size = sizeof f;
    f.contexts = AT(num_contexts);
    f.types = AT(num_types);
    f.root_node = AT(property_entry);
    f.num_contexts = 1;
    f.context_at = AT(context);
    f.num_types = 1;
    f.type_at = AT(type);
    f.property_entry = AT(name_at);
    f.name_at = AT(root);
    f.name_len = sizeof root - 1;
    memcpy(f.context, context, sizeof context);
    memcpy(f.type, type, sizeof type);
    memcpy(f.root, root, sizeof root);

    int fd = open("/dev/__properties__/property_info", O_WRONLY | O_CREAT | O_TRUNC, 0444);
    if (fd < 0 || write(fd, &f, sizeof f) != sizeof f) { perror("property_info"); return 1; }
    close(fd);
    return 0;
}

typedef int (*area_init_fn)(void);
typedef const void *(*find_fn)(const char *);
typedef int (*add_fn)(const char *, unsigned, const char *, unsigned);

static find_fn find;
static add_fn add;
static int count;

static void set(char *line) {
    char *eq = strchr(line, '=');
    if (!eq || line[0] == '#') return;
    *eq = 0;
    char *value = eq + 1;
    value[strcspn(value, "\r\n")] = 0;
    // Nilai panjang hanya boleh untuk ro.*; yang lain dilewati.
    if (strlen(value) >= 92 || strchr(line, ' ') || find(line)) return;
    if (!add(line, strlen(line), value, strlen(value))) count++;
}

int main(int argc, char **argv) {
    if (binder_nodes()) return 1;
    mkdir("/dev/__properties__", 0711);
    if (property_info()) return 1;

    void *libc = dlopen("libc.so", RTLD_NOW);
    area_init_fn init = (area_init_fn)dlsym(libc, "__system_property_area_init");
    find = (find_fn)dlsym(libc, "__system_property_find");
    add = (add_fn)dlsym(libc, "__system_property_add");
    if (!init || !find || !add) { fprintf(stderr, "fungsi property tidak ada di libc\n"); return 1; }
    // Nilai balik bukan nol juga muncul bila label SELinux gagal dipasang; yang
    // menentukan adalah apakah property bisa ditambahkan sesudahnya.
    int rc = init();

    for (int i = 1; i < argc; i++) {
        if (strchr(argv[i], '=')) {
            char buf[256];
            snprintf(buf, sizeof buf, "%s", argv[i]);
            set(buf);
            continue;
        }
        FILE *f = fopen(argv[i], "r");
        if (!f) continue;
        char line[1024];
        while (fgets(line, sizeof line, f)) set(line);
        fclose(f);
    }
    printf("envd: binder siap, %d property (area_init=%d)\n", count, rc);
    return count ? 0 : 1;
}
