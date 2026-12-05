package t33.x.y.z.handler

import t33.x.y.z.Input
import t33.x.y.z.Foo.Companion.isDisabled
import t33.x.y.z.Foo.Companion.isEnabled

fun handle(input: Input) = input.isEnabled || input.isDisabled
