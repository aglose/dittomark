package p

import android.os.storage.StorageManager
import java.io.File

fun h(file: File, sm: StorageManager) = file.getUsableSpace() + sm.let { it::getAllocatableBytes }.hashCode()
