\name{k_braced}
\alias{k_braced}
\alias{k_braced_f32}
\title{k braced}
\description{Calls the C function rm_stability_k_braced. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
k_braced(ga, gb)
k_braced_f32(ga, gb)
}
\arguments{
\item{ga}{numeric, one number.}
\item{gb}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
