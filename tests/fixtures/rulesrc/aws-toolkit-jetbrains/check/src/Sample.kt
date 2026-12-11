package check

import com.intellij.openapi.ui.DialogWrapper
import software.aws.toolkits.core.utils.getLogger

class Sample {
    private val log = getLogger<Sample>()

    fun valueOf() = Runtime.valueOf("x")
}
