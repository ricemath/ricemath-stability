\name{g_for_k_braced}
\alias{g_for_k_braced}
\alias{g_for_k_braced_f32}
\title{g for k braced}
\description{Calls the C function rm_stability_g_for_k_braced. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
g_for_k_braced(k, gb)
g_for_k_braced_f32(k, gb)
}
\arguments{
\item{k}{numeric, one number.}
\item{gb}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
