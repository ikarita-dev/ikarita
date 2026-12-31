package sqlite

import driver "modernc.org/sqlite"

func init() { driver.MustRegisterDeterministicScalarFunction("lower", 1, nil) }
