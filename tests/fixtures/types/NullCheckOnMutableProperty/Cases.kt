package nullmutable

var topProp: String? = null

class Holder(var ctorVar: String?, val ctorVal: String?) {
    var beforeVar: String? = null
    val customGetter: String?
        get() = null
    val immutableVal: String? = null

    fun checks(other: Holder, param: String?) {
        if (beforeVar != null) {
            beforeVar.length
            beforeVar.hashCode()
        } else {
            beforeVar?.length
        }
        if (null != beforeVar) {
            beforeVar.length
        }
        if (beforeVar != null && ctorVar != null) {
            val sum = beforeVar.length + ctorVar.length
        }
        if (customGetter != null) {
            customGetter.length
        }
        if (topProp != null) {
            topProp?.length
        }
        if (beforeVar != null) {
            other.beforeVar
        }
        if (ctorVal != null) {
            ctorVal.length
        }
        if (immutableVal != null) {
            immutableVal.length
        }
        if ((beforeVar != null)) {
            beforeVar.length
        }
        if (this.beforeVar != null) {
            beforeVar.length
        }
        if (other.beforeVar != null) {
            other.beforeVar.length
        }
        if (crossFileProp != null) {
            crossFileProp?.length
        }
        if (afterVar != null) {
            afterVar.length
        }
        var localVar: String? = null
        if (localVar != null) {
            localVar.length
        }
        fun shadowed(beforeVar: String?) {
            if (beforeVar != null) {
                beforeVar.length
            }
        }
        if (param != null) {
            param.length
        }
    }

    var afterVar: String? = null
}
