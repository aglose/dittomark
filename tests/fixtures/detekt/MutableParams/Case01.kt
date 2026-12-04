// errors when a Composable has a mutable parameter

@Composable
fun Something(a: ArrayList<String>) {}
@Composable
fun Something(a: HashSet<String>) {}
@Composable
fun Something(a: MutableMap<String, String>) {}
