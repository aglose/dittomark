package adversarial

// detekt's columns count UTF-16 units: a character outside the BMP is two columns.
class Astral {
    /* 😀 */ val After_Emoji = 1
    val s = "😀"; val After_Emoji_String = 1
    fun `fün 😀`() { val In_Emoji_Fun = 1 }
    val `😀` = 1
    val `é😀é` = 1; val After_Ticked_Emoji = 1
}
