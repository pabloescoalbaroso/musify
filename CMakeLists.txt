cmake_minimum_required(VERSION 3.16)

project(Musify VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_executable(Musify WIN32 src/main.cpp)
target_compile_definitions(Musify PRIVATE UNICODE _UNICODE)
target_link_libraries(Musify PRIVATE winmm comctl32 ole32 shell32)

set_target_properties(Musify PROPERTIES
    OUTPUT_NAME "Musify-Beta"
)

if(MSVC)
    target_compile_options(Musify PRIVATE /W4)
endif()
