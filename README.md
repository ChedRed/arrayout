Intended byte order:

Map:
  byte: ID
  u32: indices len (a)
  u32 * a: indices
  u32: vertices len (b)
  u32 * 6 * b: vertices
  u32: collider indices len (c)
  u32 * 3 * c: collider indices len
  u32: colliders len (d)
  u32 * 2 * d: colliders


Car:
  byte: ID
  u32: indices len (a)
  u32 * a: indices
  u32: vertices len (b)
  u32 * 6 * b: vertices
  u32: collider indices len (c)
  u32 * 3 * c: collider indices
  u32: colliders len (d)
  u32 * 2 * d: colliders
  u32: wheels len (e)
  u32 * 9 * e: wheels
