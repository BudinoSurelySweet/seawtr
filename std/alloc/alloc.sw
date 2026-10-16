(macro new
	(
		(@type)
		(
			(cast (-> @type) (call malloc (size @type)))
		)
	)
	(
		(@var_name @type)
		(
			(var @var_name (-> @type) [new @type])
		)
	)
	(
		(@var_name @type @value)
		(
			(var @var_name (-> @type) [new @type])
			(= (<- @var_name) @value)
		)
	)
)
