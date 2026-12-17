\name{ltb_moment}
\alias{ltb_moment}
\alias{ltb_moment_f32}
\title{ltb moment}
\description{Calls the C function rm_stability_ltb_moment. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
ltb_moment(e, g, iy, j, cw, l, k, kw)
ltb_moment_f32(e, g, iy, j, cw, l, k, kw)
}
\arguments{
\item{e}{numeric, one number.}
\item{g}{numeric, one number.}
\item{iy}{numeric, one number.}
\item{j}{numeric, one number.}
\item{cw}{numeric, one number.}
\item{l}{numeric, one number.}
\item{k}{numeric, one number.}
\item{kw}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
