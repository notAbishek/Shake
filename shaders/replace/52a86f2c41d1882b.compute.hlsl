// 52a86f2c41d1882b, compute: CS_MinMaxGenerateMipMaps (cascadeshadows_processing). Levels 4 to 7 of two
// pyramids over the sun's shadow map: in each texel the least and the greatest depth of the four below it. The
// first pyramid is of the solid casters, the second of those that colour the light. The tile classifier
// (9991e29f) reads the levels that fit a tile of the screen: far tiles cover much of the map and take these.
//
// One group of 8 x 8 threads per 8 x 8 texels of level 4. The console samples level 3 with a point sampler at
// u = n * (1 / w), the corner between texels n - 1 and n, and gets texel n (its sampler rounds to a 1/256 grid
// before it drops the fraction). D3D's drops the fraction: NVIDIA's reads texel n - 1 for most n where w is no
// power of two, which is the title's low (24) and medium (20, Series S) shadow quality. Every level then held
// blocks one texel up and left, 98 of 100 texels wrong on an RTX 4060, and tiles of far sunlit ground and
// leaves were taken for shadow (larpcity/larp #4426, found by aptenstudio). Here the texels are loaded.
//
// Table (user data 5): +0x0 and +0x20 the pyramids, read; +0x140 constants, at 0x150 the map's width and the
// height of one of its four cascades; +0x40, +0x120, +0x100, +0x60 levels 4 to 7 of the first, +0x80, +0xc0,
// +0xa0, +0xe0 of the second, written (least, greatest, least, least).
#include "view_heap_layout.hlsli"

cbuffer UserData : register(b0, space0) { uint4 ud[2]; };   // ud[1].y the table
ByteAddressBuffer table_lists : register(t252, space1);

uint list_word(uint b) { return table_lists.Load(((ud[1].y + b) >> 5u) << 2u); }

// Level 4 of both pyramids for the group's threads: (least, greatest) of the first, then of the second.
groupshared float4 level4[64];

// The least and greatest of four texels of level 3 that begin at `at`.
float2 of_four(uint view, uint2 at, float2 scale)
{
    Texture2D<float4> t = ResourceDescriptorHeap[min(view, NULL_SLOT)];
    uint w, h, levels;
    t.GetDimensions(0u, w, h, levels);
    uint level = min(3u, levels - 1u);
    t.GetDimensions(level, w, h, levels);
    float2 r = float2(0.0f, 0.0f);
    [unroll]
    for (uint k = 0u; k < 4u; ++k)
    {
        // The console's texel: the place over the size the title names, rounded to 1/256, within the level.
        float2 place = float2(at + uint2(k & 1u, k >> 1u)) * scale * float2(w, h);
        uint2 texel = min(uint2(floor(place + 1.0f / 512.0f)), uint2(w, h) - 1u);
        float2 v = t.Load(int3(texel, level)).xy;
        r = k == 0u ? v : float2(min(r.x, v.x), max(r.y, v.y));
    }
    return r;
}

// Both pyramids' texel over the block of 2^n x 2^n threads that begins at thread `first`.
float4 of_block(uint first, uint n)
{
    float4 r = level4[first];
    for (uint y = 0u; y < (1u << n); ++y)
        for (uint x = 0u; x < (1u << n); ++x)
        {
            float4 v = level4[first + (y << 3u) + x];
            r = float4(min(r.x, v.x), max(r.y, v.y), min(r.z, v.z), max(r.w, v.w));
        }
    return r;
}

void put(uint entry, uint2 at, float2 v)
{
    RWTexture2D<float4> t = ResourceDescriptorHeap[min(list_word(entry), NULL_SLOT)];
    t[at] = float4(v.x, v.y, v.x, v.x);
}

[numthreads(64, 1, 1)]
void main(uint3 group : SV_GroupID, uint i : SV_GroupIndex)
{
    uint2 at = (group.xy << 3u) + uint2(i & 7u, i >> 3u);

    uint e = list_word(0x140u);
    bool placed = (e >> 31u) != 0u;
    ByteAddressBuffer constants = ResourceDescriptorHeap[min(placed ? HEAP_VIEW_SLOT : e, NULL_SLOT)];
    int2 size = int2(asfloat(constants.Load2((placed ? (e << 4u) : 0u) + 0x150u))) >> 6;
    float2 scale = 1.0f / float2(size.x, size.y << 2);

    float4 v = float4(of_four(list_word(0x0u), at << 1u, scale), of_four(list_word(0x20u), at << 1u, scale));
    level4[i] = v;
    put(0x40u, at, v.xy);
    put(0x80u, at, v.zw);
    GroupMemoryBarrierWithGroupSync();

    if ((i & 9u) == 0u)
    {
        v = of_block(i, 1u);
        put(0x120u, at >> 1u, v.xy);
        put(0xc0u, at >> 1u, v.zw);
    }
    if ((i & 27u) == 0u)
    {
        v = of_block(i, 2u);
        put(0x100u, at >> 2u, v.xy);
        put(0xa0u, at >> 2u, v.zw);
    }
    if (i == 0u)
    {
        v = of_block(0u, 3u);
        put(0x60u, at >> 3u, v.xy);
        put(0xe0u, at >> 3u, v.zw);
    }
}
