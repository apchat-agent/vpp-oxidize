/* Input header for bindgen. Pulls in the parts of VPP that the safe
 * wrapper crate builds on. Must be parseable standalone with just
 * -I<vpp-install>/include. */

#include <vlib/vlib.h>
#include <vlib/unix/plugin.h>
#include <vnet/vnet.h>
#include <vnet/plugin/plugin.h>
#include <vnet/feature/feature.h>
#include <vnet/ethernet/ethernet.h>
#include <vnet/ip/ip.h>
#include <vlibapi/api.h>
#if __has_include(<vlibmemory/api.h>)
/* pre-fold layout: the vlibmemory umbrella pulls in the memory-API decls */
#include <vlibmemory/api.h>
#else
/* 27.02-rc0~929+ (2026-11-30) folded libvlibmemory into libvlib/libvlibapi:
 * the client-facing decls moved under vlib/api/api.h */
#include <vlib/api/api.h>
#endif
