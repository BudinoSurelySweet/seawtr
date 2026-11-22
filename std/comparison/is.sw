(macro is
	(
		(@number positive)
		(
			(>= @number 0)
		)
	)
	(
		(@number negative)
		(
			(<= @number 0)
		)
	)
	(
		(@var valid @path)
		(
			(if (@var)
				@path
				{}
			)
		)
	)
	(
		(@var valid @true_path @false_path)
		(
			(if @var
				@true_path
				@false_path
			)
		)
	)
	(
		(@var invalid @path)
		(
			(if (! @var)
				@path
				{}
			)
		)
	)
	(
		(@var invalid @true_path @false_path)
		(
			(if (! @var)
				@true_path
				@false_path
			)
		)
	)
)
