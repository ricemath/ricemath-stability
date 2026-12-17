\name{stability_functions}
\alias{stability_functions}
\alias{stability_functions_f32}
\title{stability functions}
\description{Calls the C function rm_stability_stability_functions. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
stability_functions(p)
stability_functions_f32(p)
}
\arguments{
\item{p}{numeric, one number.}
}
\value{A list with k and m. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
