\name{euler_load_foundation}
\alias{euler_load_foundation}
\alias{euler_load_foundation_f32}
\title{euler load foundation}
\description{Calls the C function rm_stability_euler_load_foundation. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
euler_load_foundation(e, i, l, k_f)
euler_load_foundation_f32(e, i, l, k_f)
}
\arguments{
\item{e}{numeric, one number.}
\item{i}{numeric, one number.}
\item{l}{numeric, one number.}
\item{k_f}{numeric, one number.}
}
\value{A list with k and m. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
