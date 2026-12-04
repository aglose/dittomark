package p

import java.io.File

class Unrelated { fun getAllocatableBytes(x: Int) = x }

fun g(file: File) = file.getUsableSpace() + Unrelated().getAllocatableBytes(1)
