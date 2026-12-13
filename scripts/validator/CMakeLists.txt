# Builds only Steinberg's official VST3 validator from a pinned SDK checkout
# (scripts/validate-plugin.sh sets VST3_SDK_ROOT; docs/building.md
# "Validating"). The SDK's own top-level CMakeLists also builds the hosting
# examples (editorhost needs GTK on Linux, vstgui4 is another submodule), so
# this wrapper takes the SDK's core setup verbatim and adds just the
# validator target: no example plug-ins, no GUI host, no extra submodules.
# The SDK is MIT-licensed since 3.8; nothing of it is vendored here.
cmake_minimum_required(VERSION 3.25.0)
if(NOT DEFINED ENV{MACOSX_DEPLOYMENT_TARGET})
    set(CMAKE_OSX_DEPLOYMENT_TARGET "10.13" CACHE STRING "macOS deployment target")
endif()
set(SDK_ROOT "$ENV{VST3_SDK_ROOT}")
if(NOT EXISTS "${SDK_ROOT}/public.sdk/samples/vst-hosting/validator/CMakeLists.txt")
    message(FATAL_ERROR "VST3_SDK_ROOT does not hold the pinned SDK checkout: ${SDK_ROOT}")
endif()
list(APPEND CMAKE_MODULE_PATH "${SDK_ROOT}/cmake/modules")
include(SMTG_VST3_SDK)
project(reborn-vst3-validator VERSION 3.8.1)
smtg_setup_platform_toolset()
smtg_setup_symbol_visibility()
set(ROOT "${SDK_ROOT}")
set(public_sdk_SOURCE_DIR ${SDK_ROOT}/public.sdk)
set(pluginterfaces_SOURCE_DIR ${SDK_ROOT}/pluginterfaces)
include_directories(${ROOT} ${SDK_ROOT})
set(SDK_IDE_LIBS_FOLDER FOLDER "Libraries")
smtg_create_lib_base_target()
smtg_create_pluginterfaces_target()
smtg_create_public_sdk_common_target()
smtg_create_public_sdk_target()
smtg_create_public_sdk_hosting_target()
set(VST_SDK TRUE)
add_subdirectory(
    ${SDK_ROOT}/public.sdk/samples/vst-hosting/validator
    ${CMAKE_CURRENT_BINARY_DIR}/validator
)
