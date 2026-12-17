\name{euler_load}
\alias{euler_load}
\alias{euler_load_f32}
\title{euler load}
\description{Calls the C function rm_stability_euler_load. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
euler_load(e, i, l_eff)
euler_load_f32(e, i, l_eff)
}
\arguments{
\item{e}{numeric, one number.}
\item{i}{numeric, one number.}
\item{l_eff}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
