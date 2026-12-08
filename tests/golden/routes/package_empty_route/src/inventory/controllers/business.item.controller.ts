import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import {
    CommonParamDto,
    OwnershipScope,
    ProcessCommonFind,
} from '@lumivyatechnology/nest-core';
import { BusinessAccessService } from '../../business/services/business.access.service';
import { AddItemDto } from '../dtos/add.item.dto';
import { ItemFindDto } from '../dtos/item.find.dto';
import { ItemListFilterDto } from '../dtos/item.list.filter.dto';
import { ItemEntity } from '../entities/item.entity';
import { itemFindConfig } from '../libraries/item.find.config';
import { ProcessItemData } from '../libraries/process.item.data';
import { ProcessItemList } from '../libraries/process.item.list';
import { BusinessItemService } from '../services/business.item.service';

@Controller('items')
export class BusinessItemController {
    constructor(
        private readonly businessItemService: BusinessItemService,
        private readonly businessAccessService: BusinessAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: ItemListFilterDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessItemList(
            OwnershipScope.for('business_id', business.id),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: ItemFindDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessCommonFind(
            ItemEntity,
            itemFindConfig(OwnershipScope.for('business_id', business.id)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddItemDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessItemData(
            OwnershipScope.for('business_id', business.id),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await ItemEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.for('business_id', business.id).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessItemService.updateActiveStatus(
            params.id,
            business.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessItemService.updateActiveStatus(
            params.id,
            business.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await ItemEntity.first(params.id);
        if (!OwnershipScope.for('business_id', business.id).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
