package adversarial

class Columns {
	val Tab_Indented = 1
	/* tab	inside */ val After_Tab_Comment = 1
    /* é */ val After_Accent = 1
    /* 日本語 */ val After_Cjk = 1
    val s = "é"; val After_Accent_String = 1
    fun `fün`() { val In_Accent_Fun = 1 }
    val `é` = 1
    val `éé` = 1; val After_Ticked_Accent = 1
}
