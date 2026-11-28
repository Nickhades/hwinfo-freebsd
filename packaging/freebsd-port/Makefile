# $FreeBSD$
#
# 打包说明：本目录是 FreeBSD Port 骨架，需在装有 /usr/ports 的机器上补全
# distinfo / CARGO_CRATES 校验后提交。详见同目录 README.md。

PORTNAME=	hwinfo-freebsd
DISTVERSIONPREFIX=	v
DISTVERSION=	5.2.2
CATEGORIES=	sysutils
MASTER_SITES=	GH
USE_GITHUB=	yes
GH_ACCOUNT=	Nickhades
GH_PROJECT=	hwinfo-freebsd
GH_TAGNAME=	v5.2.2

MAINTAINER=	Nickhades <Nickhades@users.noreply.github.com>
COMMENT=	Native FreeBSD hardware information tool (CLI + GTK4 GUI)
WWW=		https://github.com/Nickhades/

LICENSE=	BSD2CLAUSE APACHE20
LICENSE_COMB=	multi
LICENSE_FILE_BSD2CLAUSE=	${WRKSRC}/LICENSE
LICENSE_FILE_APACHE20=	${WRKSRC}/core-c/vendor/smbios-parser/LICENSE

USES=		cargo gnome pkgconfig
USE_GNOME=	gtk40

CARGO_BUILD=	yes
CARGO_INSTALL=	no
CARGO_BUILD_ARGS=	--workspace

# 依赖说明：libdevinfo/libgeom/libcam/libusb 均在 FreeBSD base，无需 LIB_DEPENDS；
# GTK4 由 USE_GNOME=gtk40 提供；libclang 由 bindgen 需要（构建期依赖）。
#
# 关于 vendoring：core-c/vendor/smbios-parser 是 **C 源码**（不是 Cargo vendor），
# USES=cargo 只对 crates.io 的 Rust 依赖做哈希校验，因此这里无需
# CARGO_USE_CARGO_VENDOR，也不需要额外的 files/patch-*；vendor 的 UB 补丁
# 直接维护在仓库源码中随 tarball 发布。
BUILD_DEPENDS=	llvm19>=19:devel/llvm19
MAKE_ENV+=	LIBCLANG_PATH=${LOCALBASE}/llvm19/lib

do-install:
	${INSTALL_PROGRAM} ${WRKSRC}/target/release/hwinfo ${STAGEDIR}${PREFIX}/bin/
	${INSTALL_PROGRAM} ${WRKSRC}/target/release/hwinfo-gui ${STAGEDIR}${PREFIX}/bin/

# 注意：首次提交前必须在 ports 树中运行 `make makesum` 与 `make cargo-crates`，
# 将生成的 distinfo 与（如有变化的）CARGO_CRATES 一并提交。
CARGO_CRATES=	aho-corasick-1.1.5 \
		anstream-1.0.0 \
		anstyle-1.0.14 \
		anstyle-parse-1.0.0 \
		anstyle-query-1.1.5 \
		anstyle-wincon-3.0.11 \
		async-channel-2.5.0 \
		autocfg-1.5.1 \
		bindgen-0.73.2 \
		bitflags-2.13.2 \
		cairo-rs-0.22.11 \
		cairo-sys-rs-0.22.9 \
		cc-1.12.0 \
		cexpr-0.6.0 \
		cfg-expr-0.20.11 \
		cfg-if-1.0.5 \
		clang-sys-1.9.1 \
		clap-4.6.10 \
		clap_builder-4.6.10 \
		clap_derive-4.6.9 \
		clap_lex-1.1.2 \
		colorchoice-1.0.5 \
		concurrent-queue-2.5.0 \
		crossbeam-utils-0.8.23 \
		equivalent-1.0.3 \
		event-listener-5.4.2 \
		event-listener-strategy-0.5.4 \
		field-offset-0.3.6 \
		find-msvc-tools-0.1.16 \
		futures-channel-0.3.34 \
		futures-core-0.3.34 \
		futures-executor-0.3.34 \
		futures-io-0.3.34 \
		futures-macro-0.3.34 \
		futures-task-0.3.34 \
		futures-util-0.3.34 \
		gdk-pixbuf-0.22.11 \
		gdk-pixbuf-sys-0.22.9 \
		gdk4-0.11.5 \
		gdk4-sys-0.11.5 \
		gio-0.22.11 \
		gio-sys-0.22.11 \
		glib-0.22.11 \
		glib-macros-0.22.11 \
		glib-sys-0.22.11 \
		glob-0.3.4 \
		gobject-sys-0.22.9 \
		graphene-rs-0.22.8 \
		graphene-sys-0.22.9 \
		gsk4-0.11.5 \
		gsk4-sys-0.11.5 \
		gtk4-0.11.5 \
		gtk4-macros-0.11.5 \
		gtk4-sys-0.11.5 \
		hashbrown-0.17.2 \
		heck-0.5.0 \
		indexmap-2.14.2 \
		is_terminal_polyfill-1.70.2 \
		itoa-1.0.19 \
		libc-0.2.191 \
		libloading-0.8.9 \
		log-0.4.35 \
		memchr-2.8.3 \
		memoffset-0.9.1 \
		minimal-lexical-0.2.1 \
		nom-7.1.3 \
		once_cell_polyfill-1.70.2 \
		pango-0.22.9 \
		pango-sys-0.22.11 \
		parking-2.2.1 \
		pin-project-lite-0.2.18 \
		pkg-config-0.3.34 \
		prettyplease-0.3.0 \
		proc-macro-crate-3.5.0 \
		proc-macro2-1.0.107 \
		quote-1.0.47 \
		raw-cpuid-11.6.0 \
		regex-1.13.2 \
		regex-automata-0.4.19 \
		regex-syntax-0.8.12 \
		rustc-hash-2.1.3 \
		rustc_version-0.4.1 \
		semver-1.0.28 \
		serde-1.0.229 \
		serde_core-1.0.229 \
		serde_derive-1.0.229 \
		serde_json-1.0.154 \
		serde_spanned-1.1.3 \
		shlex-2.0.1 \
		slab-0.4.12 \
		smallvec-1.16.6 \
		strsim-0.11.1 \
		syn-3.0.10 \
		system-deps-9.0.1 \
		target-lexicon-0.13.5 \
		toml-1.2.3+spec-1.1.0 \
		toml_datetime-1.1.3+spec-1.1.0 \
		toml_edit-0.25.21+spec-1.1.0 \
		toml_parser-1.1.7+spec-1.1.0 \
		toml_writer-1.2.0+spec-1.1.0 \
		unicode-ident-1.0.27 \
		utf8parse-0.2.2 \
		version-compare-0.2.1 \
		windows-link-0.2.1 \
		windows-sys-0.61.2 \
		winnow-1.0.5 \
		zmij-1.0.23

.include <bsd.port.mk>
