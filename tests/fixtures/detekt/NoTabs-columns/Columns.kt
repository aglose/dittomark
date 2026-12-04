package cases

// Issues 26, 69: columns count UTF-16 units: an emoji is two.
val s = "héllo wörld 😀"   
val t = "😀"	+ "x"
