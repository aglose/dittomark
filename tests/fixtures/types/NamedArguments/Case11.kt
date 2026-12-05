package c11

fun varargFun(str: String, vararg nums: Int) {}
fun call() {
    val nums1 = intArrayOf(1, 2, 3)
    val nums2 = intArrayOf(4, 5, 6)
    val nums3 = intArrayOf(7, 8, 9)
    varargFun("a", *nums1, *nums2, *nums3)
}
