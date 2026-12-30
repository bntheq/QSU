// SPDX-License-Identifier: GPL-2.0
// No SELinux masking or feature registration in QSU.
#include "feature/selinux_hide/selinux_hide.h"
void ksu_selinux_hide_init(void) {}
void ksu_selinux_hide_exit(void) {}
void ksu_selinux_hide_drop_backup_if_unused(void) {}
void ksu_selinux_hide_handle_second_stage(void) {}
void ksu_selinux_hide_handle_post_fs_data(void) {}
