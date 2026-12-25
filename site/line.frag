// 画素を覆う割合に、濃さをかける。文の近くでは 8% まで薄くする。色は、地に足して ink か hot になる分
in vec2 at, half_, tint, spot;
uniform vec4 size;
uniform vec4 hush[12];
out vec4 color;
void main() {
  vec2 pixel = vec2(.5 / size.z);
  vec2 cover = max(min(half_, at + pixel) - max(-half_, at - pixel), 0.) * size.z;
  float far = 1.;
  for (int i = 0; i < 12; i++) far = min(far, length(max(max(hush[i].xy - spot, spot - hush[i].zw), 0.)) / 12.);
  vec3 ink = mix(vec3(.858, .859, .855), vec3(.933, .279, .122), tint.y);
  color = vec4(ink * cover.x * cover.y * tint.x * mix(.08, 1., far), 0);
}
