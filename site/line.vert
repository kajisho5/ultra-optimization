// 線 1 本を、傾いた四角として置く。縁をぼかす分だけ、半画素ずつ広く塗る
layout(location=0) in vec4 box;
layout(location=1) in vec3 look;
uniform vec4 size;
out vec2 at, half_, tint, spot;
void main() {
  vec2 m = vec2(inversesqrt(1. + look.x * look.x), 1);
  half_ = box.zw * .5;
  at = (vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.) * (half_ + 1. / size.z / m);
  spot = box.xy + vec2(at.x - at.y * look.x, at.y);
  at *= m;
  half_ *= m;
  tint = look.yz;
  gl_Position = vec4((spot - vec2(0, size.w)) / size.xy * 2. - 1., 0, 1) * vec4(1, -1, 1, 1);
}
