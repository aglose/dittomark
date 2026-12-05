package own.extensions

import own.decl.Box
import own.decl.Holder
import own.decl.ext
import own.decl.extProp
import own.decl.memberLike
import own.decl.v2

fun exts(b: Box, h: Holder) = b.ext() + b.extProp + h.memberLike() + h.v2
