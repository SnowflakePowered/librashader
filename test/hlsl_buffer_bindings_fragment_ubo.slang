#version 450

layout(set = 0, binding = 0, std140) uniform UBO
{
    mat4 MVP;
    vec4 OutputSize;
};

layout(push_constant) uniform Push
{
    vec4 SourceSize;
} params;

#pragma stage vertex
layout(location = 0) in vec4 Position;
layout(location = 1) in vec2 TexCoord;
layout(location = 0) out vec2 vTexCoord;
void main()
{
    gl_Position = MVP * Position + vec4(params.SourceSize);
    vTexCoord = TexCoord;
}

#pragma stage fragment
layout(location = 0) in vec2 vTexCoord;
layout(location = 0) out vec4 FragColor;
layout(set = 0, binding = 0) uniform sampler2D Source;
void main()
{
    FragColor = texture(Source, vTexCoord) * OutputSize * params.SourceSize;
}
