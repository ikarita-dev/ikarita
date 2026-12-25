// The kiosk takes the bookings of the workshop.
package main

import (
	"os"

	"github.com/gin-gonic/gin"
	"gorm.io/gorm"

	"example.com/workshop/internal/models"
)

type bookings struct {
	db *gorm.DB
}

func main() {
	db, err := gorm.Open(nil, &gorm.Config{})
	if err != nil {
		panic(err)
	}
	_ = models.Migrate(db)
	engine := gin.Default()
	register(engine.Group(os.Getenv("KIOSK_PREFIX")+"/kiosk"), &bookings{db: db})
	_ = engine.Run()
}

func register(group *gin.RouterGroup, b *bookings) {
	group.GET("/bookings", b.list)
	group.POST("/bookings", b.signedIn, b.add)
	group.DELETE("/bookings/:id", b.remove)
	group.GET("/lamps", b.lamps)
}

func (b *bookings) list(c *gin.Context) {
	var all []models.Booking
	query := b.db.Preload("Notes").Order("id")
	if c.Query("desk") != "" {
		query = query.Joins("JOIN workbench ON workbench.id = bookings.desk_id")
	}
	query.Find(&all)
	c.HTML(200, "tools.html", all)
}

func (b *bookings) signedIn(c *gin.Context) {
	var desk models.Desk
	b.db.First(&desk)
}

func (b *bookings) add(c *gin.Context) {
	b.db.Create(&models.Booking{})
}

func (b *bookings) remove(c *gin.Context) {
	b.db.Where("id = ?", c.Param("id")).Delete(&models.Booking{})
}

func (b *bookings) lamps(c *gin.Context) {
	var count int64
	b.db.Model(&models.Lamp{}).Count(&count)
}
