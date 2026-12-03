# SPDX-License-Identifier: GPL-2.0
obj-m += orbit_hello.o

KDIR ?= $(HOME)/jerasol-orbit/linux
RUSTC ?= rustc
BINDGEN ?= bindgen
RUSTFMT ?= rustfmt

all:
	$(MAKE) -C $(KDIR) M=$(PWD) CC="gcc -std=gnu11" RUSTC=$(RUSTC) BINDGEN=$(BINDGEN) RUSTFMT=$(RUSTFMT) modules

clean:
	$(MAKE) -C $(KDIR) M=$(PWD) clean
