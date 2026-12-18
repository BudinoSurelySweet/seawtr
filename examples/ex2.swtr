(mod ex2
	(use stdio.h)
	(link Node Data Tag Result)
	(link define)

	(fn ex2 ( ) i32
		(
			(var res (-> Result) (call define -3 12))

			(if (== (. (<- res) tag) OK)
				(
					(var node (-> Node) (. (. (<- res) data) ok))
					(call printf "%d\n" (. (<- node) a))
					(call printf "%d\n" (. (<- node) b))
				)
				(
					(var error (-> char) (. (. (<- res) data) err))
					(call printf "%s" error)
				)
			)

			(ret 0)
		)
	)
)

(mod structures
	(use stdio.h stdlib.h)

	(struct Node
		(a u32)
		(b u32)
	)

	(enum Tag
		(OK)
		(ERR)
	)

	(union Data
		(ok (-> Node))
		(err (-> char))
	)

	(struct Result
		(tag Tag)
		(data Data)
	)

	(fn define ( (a i32) (b i32) ) (-> Result)
		(
			(var node (-> Node) (cast (-> Node) (call malloc (size Node))))

			(= (. (<- node) a) a)
			(= (. (<- node) b) b)

			(var res (-> Result) (cast (-> Result) (call malloc (size Result))))

			(if (&& (> a 0) (> b 0))
				(
					(= (. (<- res) tag) OK)
					(= (. (. (<- res) data) ok) node)
				)
				(
					(= (. (<- res) tag) ERR)
					(= (. (. (<- res) data) err) "ERRORE: Uno o più parametri sono inferiori a zero")
				)
			)

			(ret res)
		)
	)
)
