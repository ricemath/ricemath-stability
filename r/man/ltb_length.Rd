\name{ltb_length}
\alias{ltb_length}
\alias{ltb_length_f32}
\title{ltb length}
\description{Calls the C function rm_stability_ltb_length. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
ltb_length(e, g, iy, j, cw, m)
ltb_length_f32(e, g, iy, j, cw, m)
}
\arguments{
\item{e}{numeric, one number.}
\item{g}{numeric, one number.}
\item{iy}{numeric, one number.}
\item{j}{numeric, one number.}
\item{cw}{numeric, one number.}
\item{m}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
